// BAASH • the same character renderer runs in a browser and in the video exporter.
function makePlayer(surface,makeCanvas,rows){
 const screen=surface.getContext('2d',{alpha:false}),W=surface.width,H=surface.height;
 const {sin,cos,abs,exp,min,max,round,floor,PI}=Math,turn=2*PI;
 const clamp=x=>max(0,min(1,x)), smooth=x=>(x=clamp(x),x*x*(3-2*x)), bell=x=>exp(-x*x);
 const light=document.documentElement.dataset.mode==='light',bg=light?'#ffffff':'#101014', ramp=' ..::clodxkO0KXNWWM@', sparks='.,:~+*x', glyphs=Array.from(new Set(ramp+sparks+'-_=/\\'+rows.map(r=>r[0]).join(''))).join('');
 const atlas=makeCanvas(glyphs.length*16,128*24),pen=atlas.getContext('2d');
 pen.textAlign='center';pen.textBaseline='middle';pen.font='bold 17px Jet, monospace';
 const levels=light?['#c4c6cf','#5b5f6b','#23252e','#131521','#04030b','#ef9874','#ff6010','#ff4900','#db3200','#8d1d00']:['#46424c','#b3acb0','#f3e7d8','#fff8e9','#ffffff','#b72a04','#ff4c00','#ff6500','#ff991a','#fff2ab'];
 for(let i=0;i<128;i++){
  const t=(i%64)/63*3.999,a=floor(t)+(i>=64?5:0),p=t%1;
  const colors=levels.slice(a,a+2).map(h=>h.slice(1).match(/../g).map(s=>parseInt(s,16)));
  pen.fillStyle='rgb('+colors[0].map((v,j)=>round(v+(colors[1][j]-v)*p)).join(',')+')';
  pen.lineJoin='round';pen.strokeStyle=pen.fillStyle;pen.lineWidth=i>=64?.67:.21;
  for(let k=0;k<glyphs.length;k++){
   pen.strokeText(glyphs[k],k*16+8,i*24+12);pen.fillText(glyphs[k],k*16+8,i*24+12)
  }
 }
 const rand=i=>{let v=sin(i*143.439+33.373)*26823.834;return v-floor(v)};

 // F04 front portrait. Cache the static glyphs and draw only the ears and eyelids during motion.
 const sx=W/194,sy=H/76,gw=sx*1.72,gh=sy*1.28;
 const base=makeCanvas(W,H),ink=base.getContext('2d');
 ink.fillStyle=bg;ink.fillRect(0,0,W,H);
 const ears=[],eyes=[];
 function stamp(ctx,ch,c,x,y){
  ctx.drawImage(atlas,ch*16,c*24,16,24,W/2+x*sx-gw/2,H/2+y*sy/2-gh/2,gw,gh);
 }
 rows.forEach(([line,shade],j)=>{
   for(let i=0;i<line.length;i++){
    if(line[i]===' ')continue;
    const c=shade.charCodeAt(i)-35,x=i+.5-85,y=2*(j+.5-rows.length/2),ch=glyphs.indexOf(line[i]);
    const d=abs(x),ex=d-22.5,ey=j-30;
    if(j>=21&&j<=28&&d>=[32,29,28,28,28,28,28,28][j-21]&&d<55){
     const px=Math.sign(x)*29,py=2*(27.5-rows.length/2),rx=x-px,ry=y-py;
     ears.push({c,ch,x,y,px,py,rx,ry,f:smooth(Math.hypot(rx,ry)/18)});
    }else if(abs(ex)<5.35&&abs(ey)<=1) eyes.push({c,x,y,ch,ex,ey});
    else stamp(ink,ch,c,x,y);
   }
 });
 return function draw(time){
  const sec=time%6;
  const seg=(at,len)=>smooth((sec-at)/len);
  const hold=(a,b,c,d)=>seg(a,b-a)-seg(c,d-c);
  const flick=(a,b=.09)=>hold(a,a+b,a+b+.036,a+b+.19)-.18*hold(a+b+.145,a+b+.218,a+b+.237,a+b+.37);
  const l=flick(.32)+.54*flick(.79)+.83*flick(3.62),r=.56*flick(.5)+flick(2.84)+.44*flick(4.41);
  const blink=max(...[.68,3.54,5.08].map(a=>hold(a-.076,a-.008,a+.032,a+.125)));
  screen.drawImage(base,0,0);
  for(const {ch,c,x,px,py,rx,ry,f} of ears){
    const ang=Math.sign(x)*(-.26*(x<0?l:r))*f;
    stamp(screen,ch,c,px+rx*cos(ang)-ry*sin(ang),py+rx*sin(ang)+ry*cos(ang));
  }
  for(const {ch,c,x,y,ex,ey} of eyes){
   const closed=smooth((blink-.07-.24*(ey===0))/.61);
   const v=round(c%64+((ey===0?25:5)-c%64)*closed);
   if(closed>.51)stamp(screen,glyphs.indexOf(ey===0?(abs(ex)>3.5?'-':'_'):'.'),v,x,y);
   else stamp(screen,ch,(c>=64?64:0)+v,x,y);
  }
 }
}
