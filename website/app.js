const $=(s,r=document)=>r.querySelector(s), $$=(s,r=document)=>[...r.querySelectorAll(s)];
const icon=n=>'<svg class="ico" aria-hidden="true"><use href="#i-'+n+'"/></svg>';
const label=(el,s)=>{el.title=s;el.setAttribute('aria-label',s)};
const current=document.body.dataset.route;
function showTheme(name){
 for(const gallery of $$('.themeGallery')){
  const option=$('input[value="'+name+'"]',gallery);
  option.checked=true;
  $('.lang span',gallery).textContent='config.toml · '+name[0].toUpperCase()+name.slice(1);
  $('pre code',gallery).textContent='[appearance]\ntheme = "'+name+'"\nprompt = "compact"';
 }
}
for(const option of $$('.themeChoice input'))option.onchange=()=>{
 showTheme(option.value);
 try{sessionStorage.setItem('baash-preview',option.value)}catch{}
};
if($('.themeGallery')){
 let saved;
 try{saved=sessionStorage.getItem('baash-preview')}catch{}
 showTheme(($$('.themeChoice input').find(o=>o.value===saved)||$('.themeChoice input:checked')).value);
}
let refresh=()=>{};
if($('#landing')){
const stage=$('.stage'),canvas=$('canvas'),motion=matchMedia('(prefers-reduced-motion: reduce)');
let paint,paused=motion.matches,frame=0,lastDraw=0,playhead=0,artReady=false;
const scratch=Object.assign(document.createElement('canvas'),{width:1600,height:1120});
const output=canvas.getContext('2d',{alpha:false});
function fitPortrait(){
 const w=Math.min(1920,Math.max(1,Math.round(Math.min(canvas.clientWidth,canvas.clientHeight/0.7)*devicePixelRatio)));
 if(!paint||!stage.clientWidth)return;
 canvas.width=w;canvas.height=Math.round(w*.7);
 output.imageSmoothingQuality='high';
 output.drawImage(scratch,0,0,canvas.width,canvas.height);
}
new ResizeObserver(fitPortrait).observe(stage);
function renderArt(){
 if(!artReady)return;
 const draw=makePlayer(scratch,(w,h)=>Object.assign(document.createElement('canvas'),{width:w,height:h}),portrait);
 let still=false;
 paint=t=>{
  const sec=t%6;
  const moving=[[.31,1.26],[2.83,3.32],[3.46,4.11],[4.4,4.91],[5,5.22]].some(([a,b])=>sec>=a&&sec<=b);
  if(still&&!moving)return;
  still=!moving;
  draw(t,0);
  output.drawImage(scratch,0,0,canvas.width,canvas.height);
 };
 paint(playhead/1000);fitPortrait();
}
function tick(t){
 if(t-lastDraw>=32){
  playhead+=Math.min(50,t-lastDraw);lastDraw=t;
  paint(playhead/1000);
 }
 frame=requestAnimationFrame(tick);
}
let visible=true;
const reels=$$('video').map(video=>{
 const button=$('button',video.closest('figure'));
 const reel={video,button,ratio:0,stopped:motion.matches};
 if(video.requestFullscreen||video.webkitEnterFullscreen){
  const expand=document.createElement('button');
  expand.className='expand';
  label(expand,'Full screen');
  expand.innerHTML=icon('expand');
  button.after(expand);
  expand.onclick=async()=>{
   if(!video.src)video.src=video.dataset.src;
   video.controls=true;
   try{
    if(video.requestFullscreen)await video.requestFullscreen();
    else video.webkitEnterFullscreen();
   }catch{video.controls=false;notify('Open Screenshot for a larger still.')}
  };
  const reset=()=>{
   if(!document.fullscreenElement){video.controls=false;reel.stopped=video.paused;syncReels()}
  };
  video.addEventListener('fullscreenchange',reset);
  video.addEventListener('webkitendfullscreen',reset);
 }
 function update(){
  const playing=!video.paused;
  button.innerHTML=icon(playing?'pause':'play')+(playing?' Pause':' Play');
  label(button,(playing?'Pause':'Play')+' demo');
 }
 function fallback(){
  const img=document.createElement('img');
  img.src=video.poster;img.alt=video.getAttribute('aria-label');
  video.replaceWith(img);button.nextElementSibling?.remove();button.remove();reel.stopped=true;
 }
 video.onplay=video.onpause=update;
 video.onerror=fallback;
 button.onclick=()=>{
  reel.stopped=!video.paused;
  if(!reel.stopped){
   for(const other of reels) if(other!==reel)other.video.pause();
   startReel(reel);
  }else video.pause();
 };
 return reel;
});
function startReel(reel){
 const v=reel.video;
 if(!v.src)v.src=v.dataset.src;
 v.play().catch(err=>{
  if(err.name!=='AbortError')reel.stopped=true;
 });
}
function syncReels(){
 const current=reels.filter(r=>!r.stopped&&r.ratio>=.45&&r.video.isConnected)
  .sort((a,b)=>b.ratio-a.ratio)[0];
 for(const r of reels){
  if(document.fullscreenElement===r.video||r.video.webkitDisplayingFullscreen)continue;
  if(r!==current||document.hidden||$('#finder').open||$('#landing').hidden)r.video.pause();
  else if(r.video.paused)startReel(r);
 }
}
const watchReels=new IntersectionObserver(entries=>{
 for(const item of entries)reels.find(r=>r.video===item.target).ratio=item.intersectionRatio;
 syncReels();
},{threshold:[0,.45,.65,.85,1]});
for(const r of reels)watchReels.observe(r.video);
for(const button of $$('.selectors button'))button.onclick=()=>{
 for(const option of $$('.selectors button')){
  option.setAttribute('aria-pressed',String(option===button));
  document.getElementById(option.getAttribute('aria-controls')).hidden=option!==button;
 }
 syncReels();
};
refresh=()=>{
 syncReels();
 cancelAnimationFrame(frame);
 $('#pause').innerHTML=icon(paused?'play':'pause');
 label($('#pause'),paused?'Play animation':'Pause animation');
 if(visible&&paint&&!paused&&!document.hidden&&!$('#landing').hidden&&!$('#finder').open){lastDraw=performance.now();frame=requestAnimationFrame(tick)}
};
$('#pause').onclick=()=>{paused=!paused;refresh()};
motion.onchange=()=>{paused=motion.matches;for(const r of reels)r.stopped=motion.matches;refresh()};
document.addEventListener('visibilitychange',refresh);
new IntersectionObserver(es=>{visible=es[0].isIntersecting;refresh()}).observe(stage);
document.fonts.load('bold 17px Jet').catch(()=>{}).then(()=>{artReady=true;renderArt();refresh()});
refresh();
}

const trigger=$('#appearance-toggle'),root=document.documentElement;
function appearance(mode,save=false){
 root.dataset.mode=mode;
 const dark=mode==='dark';
 trigger.innerHTML=icon(dark?'sun':'moon');
 label(trigger,dark?'Switch to light mode':'Switch to dark mode');
 $('meta[name="theme-color"]').content=dark?'#0e0e11':'#ffffff';
 if(save){try{localStorage.setItem('baash-web-appearance',mode+'/cobalt')}catch{}}
}
appearance(root.dataset.mode||'dark');
trigger.onclick=()=>appearance(root.dataset.mode==='dark'?'light':'dark',true);

const articles=$$('#pages article'), byId=new Map(articles.map(a=>[a.dataset.page,a])), nav=$$('#side a'), finder=$('#finder'), input=$('#finder input'), matches=$('#matches'), mobile=matchMedia('(max-width:980px)');
const plain=el=>el.textContent.replace(/\s+/g,' ').trim();
const fold=s=>s.toLowerCase().replace(/control/g,'ctrl').replace(/ctrl[-+ ]x\s+([-+.])/g,(_,k)=>'ctrl x '+({'-':'−','+':'＋','.':'·'}[k])).replace(/[-_+./\\\s]+/g,' ').trim();
let active,headings=[],drawer='',tocLinks=[],targetPin=null;
function toggleDrawer(name=''){
 if(!$('#manual'))return;
 drawer=name===drawer?'':name;
 document.body.classList.toggle('drawer',!!drawer);$('.shade').hidden=!drawer;
 for(const [id,btn] of [['side','browse'],['toc','inside']]){
  $('#'+id).classList.toggle('show',drawer===id);$('#'+btn).setAttribute('aria-expanded',drawer===id);
 }
 $('#pages').inert=!!drawer;
 if(!drawer&&name)$(name==='side'?'#browse':'#inside').focus({preventScroll:true});
 if(drawer){const selected=$('#'+drawer+' a[aria-current]')||$('#'+drawer+' a.current')||$('#'+drawer+' a');selected?.focus({preventScroll:true});selected?.scrollIntoView({block:'nearest'})}
}
if($('#manual')){
$('#browse').onclick=()=>toggleDrawer('side');$('#inside').onclick=()=>toggleDrawer('toc');$('.shade').onclick=()=>toggleDrawer(drawer);
mobile.onchange=()=>toggleDrawer();
}
const headH=()=>$('header').offsetHeight+$('.mobilebar').offsetHeight;
function track(){
 if(!active)return;
 let index=0,threshold=headH()+84;
 headings.forEach((h,i)=>{if(h.getBoundingClientRect().top<=threshold)index=i});
 if(scrollY>0&&scrollY+innerHeight>=document.documentElement.scrollHeight-4)index=headings.length-1;
 if(targetPin&&Math.abs(targetPin.y-scrollY)<2)index=targetPin.index;
 else targetPin=null;
 tocLinks.forEach((a,i)=>{
   a.classList.toggle('current',i===index);
   if(i===index)a.setAttribute('aria-current','location');else a.removeAttribute('aria-current');
 });
}
addEventListener('scroll',track,{passive:true});addEventListener('resize',track);
// A prerelease has no GitHub /latest alias. Pin the whole page to one verified set.
let checkedRelease=false,downloadStarted=false;
const releases='https://github.com/1801-DevTeam/baash/releases';
const fallbackTag=$('[data-preview]')?.dataset.preview||document.body.dataset.previewTag;
const requiredFiles=['baash-windows-x64.zip','baash-macos-arm64.tar.gz','baash-macos-x86_64.tar.gz',
 'baash-linux-x86_64.tar.gz','baash-source.tar.gz','baash-windows-msys2-sources.zip','SHA256SUMS'];
function completePreview(r){
 return !r.draft&&r.prerelease&&/^preview-[0-9a-f]{12}$/.test(r.tag_name)&&Array.isArray(r.assets)
   &&requiredFiles.every(name=>r.assets.some(a=>a.name===name&&a.state==='uploaded'&&a.size>0));
}
for(const link of $$('a[href^="'+releases+'/download/"]')){
 link.addEventListener('pointerdown',()=>{downloadStarted=true});
 link.addEventListener('click',()=>{downloadStarted=true});
}
async function checkRelease(){
 if(!fallbackTag||checkedRelease||location.protocol==='file:')return;
 checkedRelease=true;
 try{
  const response=await fetch('https://api.github.com/repos/1801-DevTeam/baash/releases?per_page=10',{
   credentials:'omit',referrerPolicy:'no-referrer',signal:AbortSignal.timeout(4500)
  });
  if(!response.ok)return;
  const items=await response.json();
  const next=items.find(completePreview);
  if(!next||next.tag_name===fallbackTag||downloadStarted)return;
  const tag=next.tag_name;
  for(const a of $$('a[href^="'+releases+'/"]'))a.href=a.href.replace('/'+fallbackTag,'/'+tag);
  for(const block of $$('pre code')){
   if(block.textContent.includes(releases+'/download/'+fallbackTag))
    block.textContent=block.textContent.replaceAll('/'+fallbackTag+'/', '/'+tag+'/');
  }
  if($('[data-preview]'))$('[data-preview]').textContent=tag.slice(8);
 }catch{/* Offline, blocked or rate-limited. Keep the complete embedded release. */}
}
const formerSections=new Map([
 ['profiles/alacritty','profiles/match-the-colors'],['tour/test-a-script','tour/try-baash-script'],
 ['windows/check-for-ubuntu','windows/use-wsl'],['windows/build-in-ubuntu','build/linux'],
 ['windows/open-baash-again','windows/run-baash-by-name'],['install/how-to-follow-a-guide','install/choose-a-platform'],
 ['macos/get-the-tools','build/macos'],['macos/download-and-build','build/macos'],
 ['linux/install-the-tools','build/linux'],['linux/download-the-source','build/get-the-source'],
 ['linux/build-baash','build/linux']
]);
function docUrl(hash){
 if(!current)return '#'+hash;
 const [key,section]=hash.split('/');
 return routes[key]+(section?'#'+section:'');
}
function route(){
 if(!current)return offlineRoute();
 const hash=location.hash.slice(1);
 if(finder.open)finder.close();
 if(current==='home'){
  const path=formerSections.get(hash)||hash;
  if(Object.hasOwn(routes,path.split('/')[0]))location.replace(docUrl(path));
  return;
 }
 toggleDrawer();
 active=byId.get(current);
 headings=$$('h2',active);
 tocLinks=$$('#toc a');
 $('#inside').hidden=!headings.length;
 const selected=$('#side a[aria-current]');
 if(!mobile.matches&&selected)$('#side').scrollTop=Math.max(0,selected.offsetTop-innerHeight*.55);
 const target=headings.find(h=>h.id===hash);
 if(target){
  target.focus({preventScroll:true});
  document.fonts.ready.then(()=>{
   if(location.hash!=='#'+target.id)return;
   target.scrollIntoView({block:'start'});
   targetPin={index:headings.indexOf(target),y:scrollY};
   track();
  });
 }
 track();
 checkRelease();
}
function offlineRoute(){
 if(finder.open)finder.close();
 let hash=location.hash.slice(1);
 if(hash==='content'){$('#content').focus();return}
 hash=formerSections.get(hash)||hash;
 let key=hash.split('/')[0];
 if(['install','windows','linux','macos','build'].includes(key))checkRelease();
 const page=byId.get(key);
 toggleDrawer();
 if(active)active.hidden=true;
 active=page;
 document.body.classList.toggle('reading',!!page);
 $('#landing').hidden=!!page;$('#manual').hidden=!page;
 refresh();
 if(!page){document.title='BAASH · Enhanced Bash shell and BAASH Script';scrollTo(0,0);$$('.hdlink').forEach(el=>el.removeAttribute('aria-current'));if(hash)$('#content').focus({preventScroll:true});return}
 page.hidden=false;
 const title=plain($('h1',page));
 document.title=title+(key==='docs'?'':' · BAASH Docs');
 for(let a of $$('.hdlink'))a.removeAttribute('aria-current');
 $(page.dataset.group==='BAASH Script'?'.scriptlink':'#docslink').setAttribute('aria-current','page');
 nav.forEach(a=>a.removeAttribute('aria-current'));
 const entry=nav.find(a=>a.hash==='#'+key);
 entry.setAttribute('aria-current','page');if(entry.closest('details'))entry.closest('details').open=true;
 const top=$('#side');if(!mobile.matches){const box=entry.getBoundingClientRect();if(box.bottom>innerHeight-30||box.top<headH()+15)top.scrollTop+=box.top-innerHeight*.44}
 headings=$$('h2',page);$('#toc').innerHTML='<strong>On this page</strong>';
 tocLinks=headings.map(h=>{let a=document.createElement('a');a.href='#'+h.id.slice(4);a.textContent=plain(h);$('#toc').append(a);return a});
 $('#inside').hidden=!headings.length;
 const target=headings.find(h=>h.id==='sec-'+hash);
 if(key==='keys'){if(pendingKey!==null){$('.keyfilter').value=pendingKey;pendingKey=null}filterKeys()}
 const move=()=>{if(page!==active)return;if(target){target.scrollIntoView({block:'start'});targetPin={index:headings.indexOf(target),y:scrollY}}else{targetPin=null;scrollTo(0,0)}track()};
 (target||$('h1',page)).focus({preventScroll:true});move();document.fonts.ready.then(move);
}
if(!current)history.scrollRestoration='manual';
addEventListener('hashchange',route);
document.addEventListener('click',e=>{
 if(current){
  if(e.target.closest('a[href]')&&!e.metaKey&&!e.ctrlKey&&!e.shiftKey){
   if(drawer)toggleDrawer();
   if(finder.open)finder.close();
  }
  return;
 }
 const a=e.target.closest('a[href^="#"]');
 if(a&&!e.metaKey&&!e.ctrlKey&&!e.shiftKey){
  if(finder.open)finder.close();
  if(a.hash==='#content'){e.preventDefault();$('#content').focus();return}
  if(a.hash===location.hash){e.preventDefault();route()}
 }
});
function filterKeys(){
 const v=fold($('.keyfilter').value);
 const rows=$$('tbody tr',byId.get('keys'));
 rows.forEach(r=>r.hidden=!fold([...r.cells].map(plain).join(' ')).includes(v));
 $('#nokeys').hidden=rows.some(r=>!r.hidden);
 $('.tablewrap',byId.get('keys')).hidden=!$('#nokeys').hidden;
}
function applyKeySearch(){
 const field=$('.keyfilter');
 if(!field)return;
 try{
  const term=sessionStorage.getItem('baash-key-search');
  sessionStorage.removeItem('baash-key-search');
  if(term!==null){field.value=term;filterKeys()}
 }catch{}
}
if(current==='keys')applyKeySearch();
$('.keyfilter')?.addEventListener('input',filterKeys);
let toast;
function notify(s){clearTimeout(toast);$('#message').textContent=s;toast=setTimeout(()=>$('#message').textContent='',2300)}
for(let btn of $$('.copy'))btn.onclick=async()=>{
 if(btn.closest('[data-page=linux]'))downloadStarted=true;
 const code=$('pre code',btn.closest('.snippet'));
 let ok=false;
 try{await navigator.clipboard.writeText(code.textContent);ok=true}
 catch{
  const selection=window.getSelection(), range=document.createRange();range.selectNodeContents(code);
  selection.removeAllRanges();selection.addRange(range);
  try{ok=document.execCommand('copy')}catch{}
  if(ok)selection.removeAllRanges()
 }
 notify(ok?'Copied to clipboard':'Code selected. Use your copy shortcut.');
 if(ok){btn.innerHTML=icon('check');setTimeout(()=>btn.innerHTML=icon('copy'),1500)}
};
records.forEach(r=>{r.subject=fold(r.sub||r.title);r.content=fold(r.title+' '+r.sub+' '+r.body);r.terms=r.terms.map(fold)});
let pendingKey=null,highlighted=0,results=[];
function mark(n,scroll=true){
 if(!results.length){input.removeAttribute('aria-activedescendant');return}
 highlighted=(n+results.length)%results.length;
 results.forEach((el,i)=>el.setAttribute('aria-selected',i===highlighted));
 input.setAttribute('aria-activedescendant',results[highlighted].id);
 if(scroll)results[highlighted].scrollIntoView({block:'nearest'});
}
function search(){
 const query=fold(input.value), terms=query.split(' ');let list;
 if(!query){
  list=['install','tour','keys','themes','history','script'].map(id=>records.find(r=>r.hash===id))
 }else{
  list=records.filter(r=>query.startsWith('ctrl ')?r.content.includes(query):terms.every(t=>r.content.includes(t))).map(r=>{
   let score=(r.subject===query?160:r.subject.startsWith(query)?90:r.subject.includes(query)?68:0)+(r.terms.includes(query)?90:0)+(r.content.includes(query)?22:0)+terms.filter(t=>r.subject.includes(t)).length*12+(r.hash==='keys/shortcut-reference'&&query.startsWith('ctrl')?90:0);
   if(r.hash==='script'&&query==='baax')score+=140;
   if(!r.sub)score+=3;
   return {r,score}
  }).sort((a,b)=>b.score-a.score).slice(0,25).map(x=>x.r);
 }
 matches.replaceChildren();$('#searchCount').textContent=!list.length?'No matches. Try a key, flag or feature name.':list.length+' results';
 if(!list.length||!query){const p=document.createElement('p');p.textContent=query?'No matches. Try a key, flag or feature name.':'Quick links';matches.append(p)}
 results=list.map((r,i)=>{
  const a=document.createElement('a');a.href=docUrl(r.hash);a.id='result-'+i;a.tabIndex=-1;a.setAttribute('role','option');
  a.innerHTML=icon(r.sub?'hash':'file');
  const span=document.createElement('span');span.textContent=r.sub||r.title;
  let desc=r.sub?r.title:'BAASH Docs';
  if(query&&!r.subject.includes(query)){
   const hit=r.body.split(/(?<=[.!?])\s+|\n/).find(s=>fold(s).includes(query));
   if(hit){const pos=fold(hit).indexOf(query),start=Math.max(0,pos-25);desc+=' · '+(start?'…':'')+hit.slice(start,start+75)+(hit.length>start+75?'…':'')}
  }
  const small=document.createElement('small');small.textContent=desc;span.append(small);a.append(span);matches.append(a);
  if(r.hash==='keys/shortcut-reference')a.addEventListener('click',()=>{
   if(current){
    const value=r.body.split('\n').some(line=>fold(line).includes(query))?input.value:'';
    try{sessionStorage.setItem('baash-key-search',value)}catch{}
    if(current==='keys')applyKeySearch();
    return;
   }
   pendingKey=$$('tbody tr',byId.get('keys')).some(row=>fold([...row.cells].map(plain).join(' ')).includes(query))?input.value:'';
  });
  a.onpointermove=()=>mark(i,false);return a
 });
 matches.scrollTop=0;mark(0,false);
}
input.oninput=search;
function openSearch(){
 if(finder.open)return;if(drawer)toggleDrawer(drawer);
 input.value='';search();finder.showModal();input.focus();refresh();
}
$('.search').onclick=openSearch;
$('.findinput button').onclick=()=>finder.close();
finder.onclose=refresh;
finder.onclick=e=>{if(e.target===finder){let b=finder.getBoundingClientRect();if(e.clientY<b.top||e.clientY>b.bottom||e.clientX<b.left||e.clientX>b.right)finder.close()}};
if(/Mac|iPad|iPhone/.test(navigator.platform))$('.hot').textContent='⌘ K';
addEventListener('keydown',e=>{
 if(e.isComposing)return;

 if((e.metaKey||e.ctrlKey)&&e.key.toLowerCase()==='k'){e.preventDefault();finder.open?finder.close():openSearch();return}
 if(finder.open){
  if(e.key==='Escape'){e.preventDefault();finder.close();return}
  if(['ArrowDown','ArrowUp'].includes(e.key)){e.preventDefault();mark(highlighted+(e.key==='ArrowDown'?1:-1))}
  if(e.key==='Enter'&&e.target===input){e.preventDefault();results[highlighted]?.click()}
  return
 }
 if(e.target.matches('input,textarea'))return;
 if(e.key==='Escape'){

  if(drawer){const back=drawer==='side'?'#browse':'#inside';toggleDrawer();$(back).focus()}
 }
 if(e.metaKey||e.ctrlKey||e.altKey)return;
 if(e.key==='/'){e.preventDefault();openSearch()}
});
route();
