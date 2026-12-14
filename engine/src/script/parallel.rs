// SPDX-License-Identifier: GPL-3.0-or-later
//! A batch owns its workers. Only materialized values cross a task boundary.
use super::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as Order};

fn tagged(result: Result<V>) -> V {
    let (ok, value, err) = match result {
        Ok(v) => (true, v, V::Null),
        Err(e) => (false, V::Null, V::Fault(Arc::new(e))),
    };
    V::Object(
        vec![
            ("ok".into(), V::B(ok)),
            ("value".into(), value),
            ("error".into(), err),
        ]
        .into(),
    )
}
impl Env {
    pub(super) fn parallel(&mut self, p: usize, args: &[Expr]) -> Result<V> {
        if process::worker() {
            return Err(error("B2401", p, "Nested parallel_map is disabled"));
        }
        let V::List(items) = self.expr(&args[0])? else {
            return Err(invalid(p));
        };
        let (mut size, mut job, mut collect) = (0, None, false);
        for Expr(_, opt) in &args[1..] {
            let Named(key, arg) = opt else {
                return Err(invalid(p));
            };
            match (key.as_str(), self.expr(arg)?) {
                ("limit", V::N(n)) => size = n,
                ("do", V::Closure(f, vars)) => job = Some((f, vars)),
                ("on_error", _) => collect = true,
                _ => return Err(invalid(p)),
            }
        }
        let (f, vars) = job.ok_or_else(|| invalid(p))?;
        if !(1..=32).contains(&size) {
            return Err(error("B2401", p, "Expected limit from 1 to 32"));
        }
        if items.len() > LIMIT / 128 {
            return Err(limit(p));
        }
        let _guard = process::InterruptGuard::new(p)?;
        let stop = Arc::new(AtomicBool::new(false));
        let next = AtomicUsize::new(0);
        let bytes = AtomicUsize::new(0);
        let values = Mutex::new(vec![None; items.len()]);
        let failure = Mutex::new(None);
        let work = || {
            process::set_worker(stop.clone());
            while !process::interrupted() {
                let i = next.fetch_add(1, Order::Relaxed);
                let Some(item) = items.get(i) else {
                    break;
                };
                if process::interrupted() {
                    break;
                }
                let mut result = self.invoke(&f, &vars, vec![item.clone()]);
                if collect && !matches!(&result,Err(e) if e.kind=="Cancelled") {
                    result = Ok(tagged(result));
                }
                if let Ok(value) = &result {
                    let cost = value.bytes();
                    if bytes.fetch_add(cost, Order::Relaxed).saturating_add(cost) > LIMIT {
                        result = Err(limit(p));
                    }
                }
                match result {
                    Ok(v) => values.lock().unwrap()[i] = Some(v),
                    Err(e) => {
                        if !stop.swap(true, Order::AcqRel) {
                            *failure.lock().unwrap() = Some((i, e));
                        }
                        break;
                    }
                }
            }
        };
        std::thread::scope(|scope| {
            for _ in 0..items.len().min(size as usize) {
                // Match the stack available to the main evaluator for nested calls.
                if let Err(e) = std::thread::Builder::new()
                    .stack_size(8 * 1024 * 1024)
                    .spawn_scoped(scope, &work)
                {
                    stop.store(true, Order::Release);
                    return Err(ioerr(p, e));
                }
            }
            Ok(())
        })?;
        let values = values.into_inner().unwrap();
        let done = values.iter().flatten().count();
        if process::interrupted() {
            let mut err = process::cancelled(p);
            err.message = format!(
                "Interrupted. {done} completed, {} cancelled",
                items.len() - done
            );
            return Err(err);
        }
        if let Some((i, mut err)) = failure.into_inner().unwrap() {
            err.message = format!(
                "Task {} failed. {done} completed, {} cancelled. {}",
                i + 1,
                items.len() - done - 1,
                err.message
            );
            return Err(err);
        }
        Ok(V::List(
            values
                .into_iter()
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| invalid(p))?
                .into(),
        ))
    }
}
