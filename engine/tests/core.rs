// SPDX-License-Identifier: GPL-3.0-or-later
use baash_engine::api::{Failure, Request, VERSION};
use std::sync::atomic::{AtomicBool, Ordering};

#[test]
fn no_shell_or_user_profile() {
    let mut request = Request {
        api: VERSION,
        cwd: std::env::current_dir().unwrap(),
        history: vec![],
        private: true,
        candidates: vec!["one item".into(), "other".into()],
        prefix: "on".into(),
    };
    let flag = AtomicBool::new(true);
    assert_eq!(request.query(&flag).err(), Some(Failure::Cancelled));
    flag.store(false, Ordering::Release);
    let response = request.query(&flag).unwrap();
    assert_eq!(response.completions, ["one item"]);
    assert!(response
        .items
        .iter()
        .any(|item| item.command == "cargo test"));
    request.api += 1;
    assert_eq!(request.query(&flag).err(), Some(Failure::Version));
}
