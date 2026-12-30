// The first picture: the same shapes, colours and lights, but told so shortly that the card's compiler is done with them almost at once. It stands until
// the programs of the whole picture are ready, and that one then fades in over it.
import { MM, TAPE } from "./layout.ts";
import { SHEET_LINES, SHEET_WIDTH, f } from "./measures.ts";
import { RAYS } from "./shade.ts";
import { FILM } from "./tone.ts";

export const FIRST = /* glsl */ `${RAYS}
uniform vec3 exposure; uniform float share; uniform vec4 brow;  // share: how much of the picture this pass is
out vec4 color;
${FILM}
// How far the nearest thing is, and what it is: a ray goes on by so much at a time, but never further than safe. Shorter to say than where it meets each of them.
float nearest(vec3 p, float longer, out Hit hit, out float safe) {
  hit=Hit(p.z,ON_DESK,-1); safe=FAR;
  vec4 c; float r, ground; int in_=opening(p.xy,c,r,ground);
  float side=slab(p.xy-c.xy,c.zw,r), hole=max(side,ground-p.z), solid=body(p);
  if (max(solid,-hole)<hit.t) hit=Hit(max(solid,-hole),-hole<solid?ON_BODY:side>ground-p.z?IN_WELL:in_,-1);
  if (p.y<PAD.y) {
    int id=keyOf(clamp(ivec2(floor(vec2(p.x-PAD.x,PAD.y-p.y)/STEP)),ivec2(0),ivec2(4,3)),c); Cap k=capOf(id); float d=capAt(p-vec3(k.at,0),k).w;
    if (d<hit.t) hit=Hit(d,ON_KEY,id);
    if (abs(p.x)<BODY.x) safe=1.5+max(p.z-TOP-KEY-RISE,0.);  // the key beside this one may be nearer
  }
  if (tapeEnd>0.) {
    float y0, size; vec3 q=pieceOf(pieceAt(p.y),y0,size); float u=(p.y-y0)/size, y=p.y-BODY.y, high=(q.x*u+q.y)*u+q.z+(CUP*p.x+TWIST*y)*p.x, steep=(2.*q.x*u+q.y)/size;
    // A sheet of a millimetre that may curl towards the ray, which would step through it otherwise.
    vec2 e=vec2(max(abs(p.x)-PAPER,max(y-tear(p.x)-longer,-INSIDE-y)),(abs(p.z-high+.5)-.5)*inversesqrt(1.+steep*steep)*.6); float d=min(max(e.x,e.y),0.)+length(max(e,0.));
    if (d<hit.t) { hit.t=d; hit.what=ON_PAPER; }
  }
  return hit.t;
}
void main() {
  vec3 d=normalize(vec3(view.xy+along(gl_FragCoord.xy+chance[0]-.5-size*.5)*view.z,TOP)-eye), p=eye+d*(max(TOP+KEY+RISE,tapeTop+.5)-eye.z)/d.z, q=p, n=vec3(0), l; Hit hit, h; float lit=1., t=0., at_=0., before=9.;
  // Down to what the eye meets; then three looks beside that place, which tell how the surface lies; and from there to the lamp: the nearer that ray comes
  // to something on its way, the less of the lamp is seen. All with one question, for a card's compiler writes it out anew for each.
  for (int i=0,step_=0;i<80;i++) {
    float safe, far=nearest(q,step_>0&&step_<4?9.:0.,h,safe);  // how paper lies is not asked beyond its edge
    if (step_==0) {
      if (far>.004&&i<40) { q+=d*min(far,safe); continue; }
      hit=h; at_=far; p=q;
    } else if (step_<4) n[step_-1]=far-at_;
    else {
      // The nearest the ray came is between two of its steps.
      float past_=far>0.&&far<2.*before?far*far/(2.*before):0.; before=far;
      if (far<=0.||t-past_>.6) lit=clamp(.5+.5*sign(far)*sqrt(far*far-past_*past_)/(.02+(t-past_)*lampSize.y*2.),0.,lit);
      if (lit<.02||q.z>max(TOP+KEY+RISE,tapeTop)) break;
      t+=clamp(far,.1+.02*t,safe); q=p+l*t; continue;
    }
    if (step_++<3) { q=p; q[step_-1]+=.04; continue; }
    n=normalize(n); p+=n*(.05-min(at_,0.)); l=normalize(lamp-p); t=.3; q=p+l*t;  // the last step may have gone in too far
    if (dot(n,l)<=0.) { lit=0.; break; }
  }
  int what=hit.what, key=hit.key; bool high=what==ON_KEY||what==ON_BODY&&n.z>.9;
  Skin skin; if (what==ON_DESK) { skin=deskAt(p.xy); n=normalize(vec3(-skin.slope,1)); } else skin=caseAt(p.xy-(what==ON_BODY?away(p.xy,BODY,CORNER)*max(slab(p.xy,BODY,CORNER)-WORN,0.):vec2(0)));
  vec3 col=what==ON_DESK||what==ON_KEY||what==ON_BODY?skin.col:what==ON_PAPER?SHEET:what==IN_WELL?n.z>.5?vec3(.05):SHELL*.9:vec3(.12), ink=vec3(.115,.11,.1);
  // Between the keys it is dark: little of the window gets there.
  float deep=max(TOP-p.z,0.), open=what==IN_WELL?.12:what==ON_PAPER&&p.y<BODY.y-LIP?1./(1.+(3.+9.*deep)*deep):1.;
  // In the shadow of the case the desk sees less of the window too, and the nearer to its dark side, the less of the room; and so does the case between the keys.
  float near=what==ON_DESK||high&&what==ON_BODY?1.-lit:0., aside=max(body(p),0.); open*=1.-.5*near*(1.-aside*inversesqrt(aside*aside+TOP*TOP));
  // The lower the sun, the more of everything lies in the shade of what is uneven on it.
  vec3 sun=lit*lampLight(p,l)*max(dot(n,l),0.)*(what==ON_DESK?1.:.91+.15*l.z), light=(ambient(n,(high?deck:desk)*open)+windowLight(p,n)*(1.-.7*near))*open+sun, sheen=vec3(0); float drawn=0.;
  if (what==ON_DESK) { vec2 left_=foot(p.xy,lit); light=(light-sun)*left_.x+sun*left_.y; }
  // Its lit wall throws light on the boards beside it.
  if (what==ON_DESK) light+=lit*.3*exp(-aside/5.)*max(sign(p.x)*l.x,0.)*step(abs(p.y),BODY.y)*lampLight(p,l);
  if (what==ON_KEY&&n.z>.8) {
    Cap k=capOf(key); vec3 g=inSign(p.xy-k.at-vec2(0,KEY_BACK),key,k.turn); ink=vec3(.83,.815,.76);
    drawn=edgeOf(caps[key*3+2].w+letter(g.xy,signs[key]),g.z);
  } else if (what==ON_BODY&&high) { float shut=(p.y-LID-.0011*p.x)/.085; drawn=max(.94*nameAt(p.xy),.8*exp(-shut*shut)); }  // the crack of the lid
  else if (what==ON_PAPER) {
    vec2 g=vec2((p.x+PAPER-${f((TAPE.width - (TAPE.letters * 6 - 1) * TAPE.dot) / 2 * MM)})/${f(TAPE.dot * MM)}+${f(SHEET_WIDTH - TAPE.letters * 6 + 1)},(p.y-BODY.y-(${f(TAPE.first * MM)}))/${f(TAPE.line * MM)}+feed.x); int k=int(floor(g.y));
    ivec2 at=ivec2(int(floor(g.x)),(${SHEET_LINES}+lines-1-k)*8+int((1.-fract(g.y))*${f(TAPE.line / TAPE.dot)}));
    if (k>=0&&k<lines&&at.x>=0&&at.x<${SHEET_WIDTH}&&(1.-fract(g.y))*${f(TAPE.line / TAPE.dot)}<8.) { drawn=.85*texelFetch(dots,at,0).r; ink=vec3(.017,.02,.066); }
  } else if (what==ON_CELLS) col=vec3(.028,.018,.018);
  else if (what==ON_GLASS) {
    vec2 b=p.xy-under(-d,GLASS-REFLECTOR);
    if (slab(b-LCD.xy,LCD.zw,${f(2 * MM)})>0.) col=vec3(.017,.018,.017); else { col=vec3(.375,.432,.305); ink=vec3(.009,.013,.021); drawn=.965*crystal(b).x; }
  }
  if (what==ON_CELLS||what==ON_GLASS) { col=mix(mix(col,ink,drawn),skin.col,skin.third); drawn=0.; }
  if (what!=ON_PAPER&&what!=ON_GLASS) {
    // What has a gloss gives back a little of the lamp, of the window, of the one in the roof and of the room: the varnish of the desk most, the keys a dull one.
    vec3 m=reflect(d,n); float a=what==ON_KEY?.09:.009, w=skin.third*skin.third, fr=what==ON_DESK?.04:.045;
    if (what==ON_DESK) { w+=.6*lampSize.y; a=w*w; }
    float h=dot(n,normalize(l-d)); h=h*h*(a-1.)+1.;
    sheen=fr*(sun*.25*a/(h*h)+sky*(panes(p,m,sqrt(a))+roof(p,m,sqrt(a)))+around(m,deck)*open);
  }
  col=film(mix(col,ink,drawn)*light*.93+sheen,gl_FragCoord.xy);
  if (brow.a>0.&&what!=ON_PAPER) col=mix(brow.rgb,col,smoothstep(0.,brow.a,size.y-gl_FragCoord.y-.5));
  color=vec4(col,share);
}`;
