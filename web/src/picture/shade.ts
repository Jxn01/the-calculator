// The shader's second half: materials, light, and what one ray from the camera brings back.
import { ANSWER, DISPLAY, ENTRY, MM, SHEET, SOLAR, TAPE } from "./layout.ts";
import { COVER, NAME, PRINT, REACH, SIGNS } from "./legends.ts";
import { SHADE_ROOM, WINDOW } from "./leaves.ts";
import { DESK, WINDOW_GAIN } from "./light.ts";
import { ARROWS, LINE, SHEET_LINES, SHEET_WIDTH, f } from "./measures.ts";
import { GRAIN, SPREAD } from "./noise.ts";
import { SHAPES } from "./shapes.ts";
import { READ } from "./surfaces.ts";

/** Random numbers used by one ray and all that follows from it, in pairs. */
export const PAIRS = 8;

const NAME_LINES = NAME.letters.map(({ sign, x, narrow }) => `d=max(d,letter((q-vec2(${f(x)},.5))*vec2(${narrow},1),${SIGNS.indexOf(sign)}));`).join("\n  ");

export const VERTEX = /* glsl */ `#version 300 es
void main() { gl_Position=vec4(vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.,0,1); }`;

/**
 * Everything one ray from the camera needs, up to seen(): what a pixel gets from one sample.
 *
 * What the textures hold, and what is seen of them:
 * - deskColor, deskFine, caseColor, caseFine: colours, slopes and gloss of desk, body, keys and glass, with all their wear (surfaces.ts).
 * - shade: how much of the sun window and tree let through to each place of the desk. Drawn anew for a new hour and for wind (leaves.ts).
 * - legend: how far each point is from the edge of a sign: the keys and the name.
 * - dots: a row for each printed line: the entry, an answer in words, the segments of an answer in digits, the tape.
 * - grain: noise that repeats: the paper, the side of the body, the foil behind the digits and the solar cells.
 * - spread: a different offset for every pixel, so that chance is even.
 * And the numbers:
 * - view, size, eye, lens, glare: the camera. caps, came: how the keys sit, and how they came there. bend, tapeEnd, tapeTop, feed, lines: the paper.
 * - lamp, lampSize, shine, cone, through: the sun or the lamp. wall, sill, halfWindow, sky: the window. room, desk, deck: what everything else gives back.
 * - signs: the legend of each key. inkLevel, wordSize: how dark the digits are, and how large an answer in words.
 */
export const RAYS = /* glsl */ `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
${SHAPES}
uniform sampler2D spread, grain, legend, dots, shade;
uniform vec2 chance[${PAIRS}]; uniform float moment;
uniform vec3 eye, glare;  // glare: where the eye rests, and how clear the reflection in the glass is
uniform float lens;   // the radius of the opening, in millimetres
uniform vec3 shine, sky, room, desk, deck; uniform float cone;
uniform float inkLevel, wordSize; uniform int lines, signs[20];

const float PI=3.14159265;
vec2 rnd(int i) { vec2 s=texelFetch(spread,(ivec2(gl_FragCoord.xy)+ivec2(i*23,i*37))&${SPREAD - 1},0).rg; return fract(s+chance[i]); }
// Far along a path plain chance is good enough: a hash that is stirred at every call.
uvec2 luck;
vec2 more() {
  luck=luck*1664525u+1013904223u; luck.x+=luck.y*1664525u; luck.y+=luck.x*1664525u; luck^=luck>>16u;
  luck.x+=luck.y*1664525u; luck.y+=luck.x*1664525u; luck^=luck>>16u;
  return vec2(luck>>8u)/16777216.;
}

// ---- the light

const vec3 SHELL=vec3(.79,.777,.72), SHEET=vec3(.81,.79,.74), WOOD=${`vec3(${DESK.map(f).join(",")})`};

${WINDOW}
// How much more a surface mirrors the flatter it is seen; x: the cosine to its slope. Rounded that may be more than 1 where a surface looks straight
// at the eye, and a power of less than nothing is no number at all.
float glancing(float x) { x=clamp(1.-x,0.,1.); float y=x*x; return y*y*x; }
// A light at some place, and the shade before it. When the light changes, the same is asked about the light as it was.
vec3 beam(sampler2D shade_, vec3 p, vec3 l, vec3 at, vec3 strength, float cone_, float through_) {
  vec3 v=at-p; float k=dot(at,at)/dot(v,v);
  if (cone_>0.) k*=mix(1.,smoothstep(.79,.985,dot(l,normalize(at-vec3(5,-8,0)))),cone_);
  vec2 q=(p.xy-at.xy/at.z*(p.z-TOP)-view.xy)/(size*view.z*${f(SHADE_ROOM)})+.5;  // where its sunbeam crosses the height of the shade
  return strength*k*(through_>0.?textureLod(shade_,q,0.).rgb:vec3(1));
}
vec3 lampLight(vec3 p, vec3 l) { return beam(shade,p,l,lamp,shine,cone,through); }
// What a window gives to a surface that sees all of it; near the horizon it goes down slowly, because it is large.
vec3 wideLight(vec3 p, vec3 n, vec3 at, vec3 along, vec2 half_, vec3 strength) {
  vec3 v=at-p; float q=dot(v,v); v/=sqrt(q);
  float x=dot(n,v), s=.3; x=x>s?x:x<-s?0.:(x+s)*(x+s)/(4.*s);
  return strength*(${f(WINDOW_GAIN)}*4.*half_.x*half_.y/PI*max(dot(v,vec3(-along.y,along.x,0)),0.)/q*x);
}
// A second window in the slope of the roof, behind a thin blind of linen, about as bright as paper in the sun. Too weak to light anything, but
// whatever has a gloss shows it: the glass its corner, the keys a broad sheen that is different on each. It hangs so that its corner stays above the digits.
vec3 roof(vec3 p, vec3 d, float blur, vec3 air) {
  if (d.z<.3) return vec3(0);
  float far=1500./(eye.z-TOP); vec2 g=p.xy+d.xy/d.z*1500.+far*glare.xy-(1.+far)*DISPLAY.xy; float s=g.x*.97+g.y*.24, t=g.y*.97-g.x*.24, e=.8*far*lens+blur*1500.;  // the lens is set to the calculator: what stands so far behind the mirror is not sharp
  // The tree stands over the house as well. Its leaves are dark before the sky, but the edge of the frame stays clear of them.
  float leaf=sin(s*.16+1.7*sin(t*.11+.4*sin(air.x))+.2*sin(air.y))+sin(t*.21-1.3*sin(s*.09+1.)+.25*sin(air.x+2.))+.6*sin(s*.37+t*.29+.3*sin(air.z));
  leaf=ramp(leaf-.7,.9+.1*e)*(1.-ramp(blur-.05,.04))*smoothstep(6.,34.,min(18.-s,t-19.));
  return vec3(.42,.4,.33)*through*(1.-.32*leaf)*(1.-ramp(s-18.,e))*ramp(s+700.,e)*(1.-.85*(ramp(s+33.,e)-ramp(s+27.,e)))*ramp(t-19.,e)*(1.-ramp(t-700.,e));
}
vec3 roof(vec3 p, vec3 d, float blur) { return roof(p,d,blur,vec3(0)); }  // in still air, as all light that is kept
vec3 windowLight(vec3 p, vec3 n) { return wideLight(p,n,wall,sill,halfWindow,sky); }
// The sun comes through haze and through glass that nobody has cleaned lately: a quarter of its light from a wide ring around its small disc. So a
// shadow is sharp where it touches what throws it, and has a soft skirt further away.
vec3 toDisc(vec3 p, vec2 r, vec3 at, float radius) {
  vec3 w=normalize(at-p), u=normalize(cross(w,vec3(0,1,.01))), v=cross(w,u); float a=2.*PI*r.x, k=(r.y-.74)/.26;
  return normalize(at+(u*cos(a)+v*sin(a))*(at.z<1000.?sqrt(r.y):k<0.?.62*sqrt(r.y/.74):.62+4.6*k*sqrt(k))*radius-p);
}
vec3 toLamp(vec3 p, vec2 r) { return toDisc(p,r,lamp,lampSize.x); }
vec3 toWindow(vec3 p, vec2 r) { r=r*2.-1.; return normalize(wall+sill*halfWindow.x*r.x+vec3(0,0,halfWindow.y*r.y)-p); }
// What lies below a surface: the desk, or for the keys the top of the body between them.
// Under a wall that faces away from the light it is in shadow. For the walls of a key that is only a first guess that saves samples: the rays put
// it right. The dark side of the body looks over its own shadow, a strip as wide as the wall is high and the light low. What it sees of the bright
// desk behind that is known exactly, and r chooses one spot there, as often as the wall sees it, to ask for the light there.
bool darkSide(int what, vec3 p, vec3 n) { return what==ON_BODY&&p.z<TOP-.003&&dot(n,lamp-p)<0.; }
vec3 below(int what, vec3 p, vec3 n, vec2 r) {
  if (what==IN_WELL) return deck*.12;
  if (darkSide(what,p,n)) {
    vec3 l=normalize(lamp-p); vec2 out_=normalize(n.xy+1e-5); float w=max(TOP*max(-dot(l.xy,out_),0.)/l.z-1.-slab(p.xy,BODY,CORNER),0.), sees=p.z/sqrt(p.z*p.z+w*w+1e-4);
    float far=p.z*sqrt(max(1./(sees*sees*(r.x*.98+.01)*(r.x*.98+.01))-1.,0.)), aside=(r.y-.5)*1.6;
    vec3 there=vec3(p.xy+out_*far+vec2(-out_.y,out_.x)*far*aside,0), k=normalize(lamp-there);
    return max(desk-WOOD*shine*normalize(lamp).z,0.)*mix(.25,1.,sees)+WOOD*lampLight(there,k)*k.z*sees;
  }
  return (what==ON_KEY||what==ON_BODY&&p.z>TOP-.003 ? deck : desk)*mix(.25,1.,step(0.,dot(n,lamp-p)));
}
// The room is a little brighter on the side of the window.
vec3 around(vec3 d, vec3 low, vec3 strength, vec3 along) { return d.z<0. ? low : strength*(1.+.45*dot(d,vec3(-along.y,along.x,0))); }
vec3 around(vec3 d, vec3 low) { return around(d,low,room,sill); }
vec3 ambient(vec3 n, vec3 low) { return mix(low,room*(1.+.3*dot(n,vec3(-sill.y,sill.x,0))),.5+.5*n.z); }

// ---- the materials

${READ}
// So far out the pictures show the case.
const float WORN=OUT-.1;
const vec3 GRIME=vec3(.10,.07,.038);

// Where the shell was thicker while it cooled, over the posts for its screws, it has sunk in by a hair: the slope of these dents.
const vec2 POSTS[5]=vec2[](${[[54, DISPLAY.y + DISPLAY.height + 11], [269, DISPLAY.y + DISPLAY.height + 11], [137, SOLAR.y + 17], [21, SHEET.height - 12], [309, SHEET.height - 12]].map(([x, y]) => `vec2(${f((x! - SHEET.width / 2) * MM)},${f((SHEET.height / 2 - y!) * MM)})`).join(",")});
vec2 sunk(vec2 p) { vec2 s=vec2(0); for (int i=0;i<3;i++) { vec2 q=p-POSTS[i]; s+=q*exp(-dot(q,q)/3.4); } return s; }

// soft: how far light creeps round an edge before it comes out again, its way inside the plastic over the radius of the edge.
struct Surface { vec3 n, g, col, soft; float rough, gloss; };

vec3 plastic(int key) { return key==4 ? vec3(.66,.07,.032) : key%5>2 ? vec3(.225,.213,.184) : vec3(.026,.021,.018); }
vec4 grainAt(vec2 p, float texel) { return (textureLod(grain,p/(texel*${f(GRAIN)}),max(0.,log2(view.z/texel)))-.5)/.17; }
float letter(vec2 q, int k) {
  q=q/${f(COVER)}+.5;
  if (q.x<=.01||q.x>=.99||q.y<=.01||q.y>=.99||k<0) return 0.;
  return textureLod(legend,vec2((float(k)+q.x)/${f(SIGNS.length)},q.y),0.).r;
}
// Where a place on a key lies in its sign, which is one tall, and in z how many millimetres that is. The zero grows with its key, most in width.
vec3 inSign(vec2 q, int key, float turn) {
  vec4 off=caps[key*3+2]; bool pale=key%5>2&&key!=4; float high=${f(PRINT.height)}*(key==15?${f(PRINT.zero)}:1.);  // printed by a pad that never comes down quite in the middle
  return vec3((turned(q,turn+off.z)+off.xy)/vec2(key==15?high*${f(PRINT.wide)}:high,high)+vec2(0,pale?${f(PRINT.sum)}:signs[key]==signs[17]?${f(PRINT.mark)}:0.),high);
}
float edgeOf(float s, float height) { float k=(view.z*.35+.012)/(height*${f(2 * REACH)}); return smoothstep(.5-k,.5+k,s); }
float nameAt(vec2 p) {
  vec2 q=(p-vec2(${f((20 - SHEET.width / 2) * MM)},${f((SHEET.height / 2 - SOLAR.y - SOLAR.height / 2) * MM - NAME.height / 2)}))/${f(NAME.height)};
  if (q.x<-.1||q.x>${f(NAME.end + 0.1)}||q.y<-.1||q.y>1.1) return 0.;
  float d=0.;
  ${NAME_LINES}
  return edgeOf(d+${f(NAME.heavier)},${f(NAME.height)});
}

// Printed by a wheel that strikes one sign after the other through a ribbon: strokes, not dots, for whatever lies side by side has run together. No blow is
// like the next: one sign comes darker, one a hair higher, most are weaker on the side where the wheel leaned away, and the ribbon is worn in stretches.
float printed(vec2 p) {
  float v=(p.y-BODY.y-(${f(TAPE.first * MM)}))/${f(TAPE.line * MM)}+feed.x-${f(TAPE.dot / TAPE.line)}, k=floor(v), line=feed.y-k;  // the cell of a line begins a dot above it, for some signs sit high
  if (k<0.||k>=float(lines)) return 0.;
  vec2 g=vec2((p.x+PAPER-${f((TAPE.width - (TAPE.letters * 6 - 1) * TAPE.dot) / 2 * MM)})/${f(TAPE.dot * MM)}+${f(SHEET_WIDTH - TAPE.letters * 6 + 1)},(1.-v+k)*${f(TAPE.line / TAPE.dot)}-1.);
  float sign_=floor((g.x+.5)/6.); vec4 own=fract(sin(line*vec4(12.99,39.35,73.16,27.17))*43758.5)-.5, blow=fract(sin(dot(vec2(sign_,line),vec2(12.99,78.23))*vec4(1,1.3,1.7,2.1))*43758.5)-.5, n=grainAt(p-vec2(0,feed.z),.05), m=grainAt(p-vec2(0,feed.z),.11);
  g+=vec2(.9*own.x+.3*blow.x,.12*sin(g.x*.11+line*2.)-.05+.3*own.y+.007*own.z*(g.x-120.)+.42*blow.y*blow.y*sign(blow.y)*2.);
  // The four middles of dots around the place: which of them are printed, and what is printed between them.
  ivec2 at=ivec2(floor(g-.5)); vec2 u=g-.5-vec2(at); bool on[4]; float far=9., alone=0.;
  for (int i=0;i<4;i++) { ivec2 c=at+ivec2(i&1,i>>1); vec2 t=texelFetch(dots,ivec2(c.x,(${SHEET_LINES}+lines-1-int(k))*8+c.y),0).rg; on[i]=c.x>=0&&c.x<${SHEET_WIDTH}&&c.y>=0&&c.y<8&&t.x>=.5; if (on[i]) { far=min(far,length(u-vec2(i&1,i>>1))); alone=max(alone,t.y); } }
  if (on[0]&&on[1]) far=min(far,abs(u.y)); if (on[2]&&on[3]) far=min(far,abs(u.y-1.)); if (on[0]&&on[2]) far=min(far,abs(u.x)); if (on[1]&&on[3]) far=min(far,abs(u.x-1.));
  if (on[0]&&on[3]&&!on[1]&&!on[2]) far=min(far,abs(u.x-u.y)*.707); if (on[1]&&on[2]&&!on[0]&&!on[3]) far=min(far,abs(u.x+u.y-1.)*.707);
  // No stroke is ever so faint that a digit could be taken for another, and least of all where it is hardly wider than a pixel. The blow is the same for a digit
  // and for a point, so what has few dots comes darker and a little wider: without its points a division is a subtraction. Large, every sign is seen anyway.
  float least=min(.3+2.3*view.z,.83); if (on[0]&&on[1]&&on[2]&&on[3]) far=0.; if (alone>.05) { far-=(.17+.43*alone)*view.z; least=min(least+.22+.15*alone,.94+.06*alone); }
  if (far>1.2) return 0.;
  vec2 lies=vec2(g.x-6.*sign_-2.5,g.y-3.5)/3.5; float worn=fract((floor(own.w*5.+3.5)-${f(TAPE.letters - 1)}+sign_)*.075);  // the ribbon is used up further and further, and fresh again for the last signs of a line
  float strong=1.02+.5*own.y+.4*blow.z-.3*worn-.42*max(dot(lies,vec2(cos(blow.w*6.3),sin(blow.w*6.3)))-.1,0.)-.12*max(n.b+.6*m.b,0.)-.07*sin(g.x*3.9+g.y*.6)*sin(g.y*3.9-g.x*.6);  // and it is cloth
  // Where the blow was weak the ribbon has not reached down between the fibres.
  strong=clamp(strong,.74,1.);
  return max(strong*(1.-.72*smoothstep(.75,1.9,n.r*.7+m.r-1.6*(strong-.75))),least)*(1.-smoothstep(-.13,.13,far-max(.5+.09*blow.z+.1*own.x,.5)+.06*n.a+.05*m.a));
}

// Paper that has been touched and pressed flat again keeps soft folds: where one runs, which way, how long it is and how steep. They come again with the tape.
const vec4 FOLDS[6]=vec4[6](vec4(-9.,8.,.5,13.),vec4(17.,-3.,2.5,9.),vec4(3.,-17.,-.25,17.),vec4(-21.,-12.,1.15,8.),vec4(22.,14.,.8,6.),vec4(-16.,21.,2.9,10.));
// Where it is pulled out of the slot a little askew it puckers: across, how far that leans, and how far up it reaches.
const vec3 PUCKERS[4]=vec3[4](vec3(-20.5,.34,5.),vec3(-6.,-.16,3.4),vec3(11.5,.22,6.5),vec3(24.,-.4,4.2));
vec2 folded(vec2 p, vec2 on) {
  vec2 sum=vec2(0); on.y=mod(on.y+16.,58.)-29.;
  float v=p.y-BODY.y+LIP;
  for (int i=0;i<4;i++) { float off=on.x-PUCKERS[i].x-PUCKERS[i].y*v-.25*sin(v*.9+float(i)); sum.x+=1.3*off/(abs(off)+.12)*exp(-abs(off)/.8-max(v,0.)/PUCKERS[i].z); }
  for (int i=0;i<6;i++) {
    vec2 along_=vec2(cos(FOLDS[i].z),sin(FOLDS[i].z)), q=on-FOLDS[i].xy; float t=dot(q,along_)/FOLDS[i].w, off=dot(q,vec2(-along_.y,along_.x))+.5*sin(t*5.+float(i))+.2*sin(t*13.);
    sum+=vec2(-along_.y,along_.x)*off/(abs(off)+.16)*exp(-abs(off)/1.5)*max(1.-t*t,0.);
  }
  return sum;
}

Surface look(Hit hit, vec3 p) {
  Surface s; s.soft=vec3(0); s.g=s.n=vec3(0,0,1); s.rough=.4; s.gloss=.04;
  if (hit.what==ON_DESK) {
    Skin w=deskAt(p.xy);
    // Finer than the picture of the desk is: the fibres, long along the grain.
    vec4 far=grainAt(p.xy*vec2(.055,1.)+3.,.045), near=grainAt(p.xy*vec2(.16,1.),.02); float dark=smoothstep(.7,2.4,far.r+.5*near.g);
    s.col=w.col*(1.+.045*far.g+.035*near.r)*(1.-.24*dark); s.rough=w.third+.08*dark; s.n=normalize(vec3(-w.slope,1));
  } else if (hit.what==ON_PAPER) {
    s.g=paperSlope(p.xy); float deep=p.y<BODY.y-LIP?max(TOP-p.z,0.):0.; vec2 on=p.xy-vec2(0,feed.z); vec4 a=grainAt(on,.04), b=grainAt(on*vec2(1,.55),.09);  // the grain comes out with the paper
    // It is smooth, but it has lain about and been damp: long shallow waves and a few folds that only the light shows.
    // Where it is bent over the lip of the slot it is taut, and has none of them.
    vec2 wave=vec2(sin(on.x*.31+.9*sin(on.y*.13))+.7*sin(on.x*.17-on.y*.36+1.),sin(on.y*.27+.8*sin(on.x*.11)+2.)+.7*sin(on.y*.61+on.x*.13));
    s.n=normalize(s.g+vec3((a.rg*.009+b.rg*.008+.075*wave+.3*folded(p.xy,on)+vec2(.07*sin(on.y*.047+1.)*on.x/PAPER,.05*sin(on.x*.06+on.y*.021)))*smoothstep(-.6,2.5,p.y-BODY.y+LIP),0));
    // It has yellowed, more towards the end that has hung out in the light, and fingers have been on it.
    vec4 blot=grainAt(on,1.9), fleck=grainAt(on*vec2(1.,.7)+3.,.13), smear=grainAt(on*vec2(1,.6)+7.,.45); float hung=exp(-max(tear(p.x)-p.y+BODY.y,0.)/7.), touched=smoothstep(.4,2.2,blot.b+.5*smear.r+.9*hung);
    s.col=mix(SHEET*(1.+.016*a.a+.02*b.b+.014*blot.g+.022*fleck.r)*(1.-.2*smoothstep(2.5,3.1,fleck.b))*(1.-vec3(.02,.045,.115)*(.45+.4*hung+.12*blot.r))*(1.-touched*vec3(.05,.065,.085)),vec3(.017,.02,.066),printed(p.xy)*.95)/(1.+(3.+9.*deep)*deep); s.rough=.75; s.gloss=.03;
    // Where it was torn the smooth skin is gone, here for a hair's width and there for more: rough fibres, thinner and thinner, and what lies below shines through.
    float end=(tear(p.x)-p.y+BODY.y)*.8, k=clamp(1.-end/(.03+.3*max(b.b+.8*sin(p.x*.7+.9*sin(p.x*1.9)),0.)+max(.7+.4*b.b,.2)*ran),0.,1.);
    s.n=normalize(s.n+vec3(k*(.13*a.rg+.1*b.rg),0)); s.col*=mix(vec3(1),vec3(.95,.9,.79),k*(.8+.7*a.b));
  } else if (hit.what==ON_BODY) {
    float worn, grime=0.; vec2 at=p.xy;
    if (p.z>TOP-.003) {
      vec4 c; float r, z; opening(p.xy,c,r,z);
      float e=slab(p.xy-c.xy,c.zw,r), k=clamp(1.-e/(.26+.07*sin(p.x*.37+p.y*.29)*sin(p.x*.11+1.)),0.,1.); worn=k; vec2 to=-away(p.xy-c.xy,c.zw,r)*k*k*1.5;
      // Around the keys the edge is rolled in. What is seen of so small a round is where it turns the light, so its height is left out.
      if (p.y<PAD.y) { k=clamp(1.-e/ROLL,0.,.97); to=-away(p.xy-c.xy,c.zw,r)*k/sqrt(1.-k*k); worn=k*(1.-k)*3.; }
      // The sheet of plastic is a little bowed and dented.
      s.n=normalize(vec3(to+p.xy*.0013+sunk(p.xy)*.022,1));
    } else {
      // Light goes in on one side of the round edge and comes out on the other.
      at-=away(at,BODY,CORNER)*max(slab(at,BODY,CORNER)-WORN,0.);
      s.g=s.n=bodySlope(p); float turned_=(1.-s.n.z)*1.81; worn=turned_<1.?4.*turned_*(1.-turned_):0.; s.soft=vec3(.34,.27,.2)*worn;
      // Where lid and tub meet there is a gap, nowhere quite as wide as beside it, between two edges that are a little round. They are only
      // seen on the side of the lamp: on the other one they hide from each other what they would show, and the gap is all there is.
      s.col=vec3(1); float gap=.2+.09*sin(p.x*.13+p.y*.07+1.)+.05*sin(p.y*.31-p.x*.23), t=(SEAM-p.z)/gap;
      if (t>0.) s.col*=vec3(.96,.95,.92);  // of another batch of plastic
      if (abs(t)<5.) { s.col*=1.-.9*exp(-t*t*t*t); s.n=normalize(s.n+vec3(0,0,(t<0.?-.5*exp(-t*t*.5):1.3*exp(-(t-1.6)*(t-1.6)))*smoothstep(0.,.3,dot(s.g,normalize(lamp-p))))); }
      // What a pocket has rubbed into it for years stays there, and above and below it a ragged edge of that.
      vec4 rag=grainAt(vec2(p.x+p.y,p.z*1.7),.21); grime=exp(-abs(t)/max(2.+.7*rag.r,.8))*smoothstep(-.9,.9,rag.b+.8*sin(p.x*.19-p.y*.11)+.3);
    }
    Skin w=caseAt(at); s.rough=w.third; vec3 tooth=vec3(-w.slope*(1.-.4*worn),0);
    s.col=mix(p.z>TOP-.003?w.col:w.col*s.col,GRIME,.8*grime);
    if (p.z>TOP-.003) s.col=mix(s.col,vec3(.115,.11,.1),nameAt(p.xy)*(.94-.6*smoothstep(-.2,1.6,1.3*grainAt(p.xy*vec2(1,.6),.09).b+.6*sin(p.x*.8+.7*p.y))));  // thumbs have worn the print
    // The lid over the roll: a crack across the case, not closed everywhere alike, with edges that are a little round.
    float shut=(p.y-LID-.0011*p.x)/(.085+.02*sin(p.x*.09+1.));
    if (abs(shut)<3.5&&p.z>SEAM+.01) { float u=abs(shut)-1.2; s.col*=1.-.86*exp(-shut*shut); s.n=normalize(s.n-vec3(0,sign(shut)*(shut>0.?.55:.38)*exp(-u*u*3.),0)); }
    if (p.z>TOP-.003) s.g=s.n;  // whether light gets to a wall depends on the wall, not on what is drawn on it
    s.n=normalize(s.n+tooth); s.rough-=.06*worn;
  } else if (hit.what==IN_WELL) {
    vec4 c; float r, z; opening(p.xy,c,r,z);
    if (p.z<z+.01) { s.col=p.y>SOLAR.y?vec3(.012):caseAt(p.xy).col; s.rough=.6; } else { s.g=s.n=vec3(-away(p.xy-c.xy,c.zw,r),0); s.col=SHELL*.9; }
  } else if (hit.what==ON_KEY) {
    Cap c=capOf(hit.key); vec2 q=p.xy-c.at;
    s.n=s.g=capSlope(vec3(q,p.z),c); vec2 out_=s.n.xy/max(length(s.n.xy),1e-4); float wall=dot(abs(out_),TAPER)-out_.y*BACKWARD;
    wall*=inversesqrt(1.+wall*wall); float worn=clamp((s.n.z-wall)/(1.-wall),0.,1.); worn*=4.*(1.-worn); worn*=worn;  // on the edge between wall and top
    q.y-=KEY_BACK;
    // Its edge is not the same all around: here rubbed smooth, there still as it came out of the mould, and nowhere quite straight.
    vec4 uneven=grainAt(p.xy+vec2(37.3,53.1)*float(hit.key),1.3);
    vec3 sign_=inSign(q,hit.key,c.turn); vec2 at=sign_.xy; float height=sign_.z; int k=signs[hit.key];
    vec4 off=caps[hit.key*3+2], thin=grainAt(q*vec2(1,.45)+float(hit.key)*7.7,.33);
    // The pictures are taken from above, so a wall would only have streaks of them: it has what lies inside its edge, folded down.
    float low=max(c.top-p.z-.35,0.); Skin use=caseAt(p.xy-out_*1.3*low); use.col*=1.-.4*smoothstep(1.2,3.6,low+.5*uneven.b); vec3 own=plastic(hit.key); float dirt=smoothstep(.015,.13,abs(use.col.g-own.g));
    // Under the finger, which comes down beside the middle, the print wears: first its edges, then thin places in it. It stays easy to read.
    vec2 rubbed=(q+vec2(0,1.2)+7.*off.xy)/vec2(3.4,4.4); float rub=USED[hit.key]*exp(-dot(rubbed,rubbed)), ink=off.w+.02*thin.a+.03*uneven.a-.05*rub, drawn=letter(at,k);
    // On the 0, the 1 and the = the pad has lifted, or a nail has scraped: at one side the ink has gone, in flakes.
    vec2 side=hit.key==15?vec2(-1,-.75):hit.key==10?vec2(.6,-1.2):vec2(2.3,-1.2); float lost=hit.key==15||hit.key==10||hit.key==14?.86*smoothstep(.6,.7,dot(at,side)+.13*grainAt(q,.12).r+.09*thin.r+.1*uneven.g):0.;
    float whole=edgeOf(ink+drawn,height)*step(.5,s.n.z), w=whole*(1.-(hit.key%5>2?.22:.4)*smoothstep(.3,.75,.75*rub-.12+.4*thin.b+.12*uneven.b))*(1.-lost);
    // The ink stands a little above the key: its edge towards the light is brighter, and beyond the other one lies a thread of shadow.
    float up=(edgeOf(ink+letter(at+normalize(lamp.xy)*.045/height,k),height)*step(.5,s.n.z)-whole)*(1.-lost);
    s.col=mix(use.col*(1.-.45*max(up,0.)),mix(vec3(.83,.815,.76)*(1.+.1*max(-up,0.)+.03*uneven.b)*mix(vec3(.93,.915,.88),vec3(1),fract(float(hit.key)*.37+.2)),vec3(.34,.29,.21),.6*dirt),w);
    // The print is a skin of ink, duller than the plastic, so the sheen of a key breaks at it, until fingers have polished both.
    float flank=1.-smoothstep(wall,wall+.25,s.n.z);  // the walls are as dull as the mould left them, for no finger rubs there
    s.n=normalize(s.n+vec3(worn*.05*uneven.rg-use.slope*(1.-.6*w),0));
    s.rough=clamp(use.third+caps[hit.key*3+1].w+.08*flank+.08*w*(1.-.7*rub),.2,.72); s.gloss=.045-.012*w*(1.-rub);
    s.soft=min(1.,3.*worn)*(hit.key==4 ? vec3(.6,.16,.08) : hit.key%5>2 ? vec3(.2,.18,.15) : vec3(.04));
    s.col*=1.+.1*worn;
  }
  return s;
}

// ---- light that comes over other surfaces

// A surface as another one sees it: its colour and the way it faces, without grain, print or gloss.
struct Plain { vec3 n, col; };
Plain plain(Hit hit, vec3 p, vec3 d) {
  Plain s=Plain(vec3(0,0,1),vec3(.12));
  if (hit.what==ON_DESK) s.col=WOOD;
  else if (hit.what==ON_PAPER) { s.col=SHEET; s.n=paperSlope(p.xy); if (dot(s.n,d)>0.) s.n=-s.n; }
  else if (hit.what==ON_BODY) { s.col=SHELL; if (p.z<TOP-.003) s.n=bodySlope(p); }
  else if (hit.what==ON_KEY) { Cap c=capOf(hit.key); s.col=plastic(hit.key); s.n=capSlope(vec3(p.xy-c.at,p.z),c); }
  else if (hit.what==IN_WELL) {
    vec4 c; float r, z; opening(p.xy,c,r,z);
    if (p.z<z+.01) s.col=vec3(.05); else { s.col=SHELL*.9; s.n=vec3(-away(p.xy-c.xy,c.zw,r),0); }
  }
  return s;
}
vec3 scatter(vec3 n, vec2 r) {
  vec3 t=normalize(cross(n,abs(n.x)>.7?vec3(0,1,0):vec3(1,0,0))); float a=2.*PI*r.x, k=sqrt(r.y);
  return normalize((t*cos(a)+cross(n,t)*sin(a))*k+n*sqrt(1.-r.y));
}
// The light that reaches q from direction v, less what was counted there already, as if nothing stood around it. So a ray into the open
// changes nothing, and only surfaces close to others need many samples. A path goes on as often as its last surface is bright.
vec3 beyond(vec3 q, vec3 v, vec3 counted, int what, int own) {
  vec3 sum=vec3(0), part=vec3(1), low, e, direct; Plain s; float stay; bool asks=false, dark;  // asks: whether this ray looks for the light
  for (int i=0,n=0;n<6;n++) {
    Hit h=meet(q,v,what,own);
    if (asks) { if (h.what==NOTHING) e+=direct; }
    else {
      if (h.what==NOTHING) break;
      sum-=part*counted;
      vec3 p=q+v*h.t; s=plain(h,p,v); q=p+s.n*.008; what=h.what; own=h.key; part*=s.col; dark=darkSide(what,p,s.n);
      low=below(what,p,s.n,more()); e=ambient(s.n,low);
      vec2 r=i==0?rnd(5):more(), u=i==0?rnd(6):more(); stay=r.y;
      // One of the two lights, the stronger one more often.
      vec3 l=toLamp(q,u), wide=windowLight(q,s.n); direct=lampLight(q,l)*max(dot(s.n,l),0.); float k=(direct.g+1e-6)/(direct.g+wide.g+2e-6);
      if (r.x>=k) { l=toWindow(q,u); direct=wide; k=1.-k; }
      direct/=k;
      if (dot(s.n,l)>0.) { v=l; asks=true; continue; }
    }
    asks=false; sum+=part*e;
    float on=min(max(part.r,max(part.g,part.b)),.9);
    if (i==2||stay>on||dark) break;
    part/=on; v=scatter(s.n,i==0?rnd(7):more()); counted=around(v,low); i++;
  }
  return sum;
}

// ---- the display and the solar cells: a clear window with something under it

const float DENSE=1.49;
vec2 under(vec3 l, float depth) { return l.xy/DENSE*depth/sqrt(1.-dot(l.xy,l.xy)/(DENSE*DENSE)); }

// The sheet holds how dark each part is, and how much that has changed since the last picture.
vec2 sheetDots(vec2 s, float right, float top, float pitch, int row, int rows) {
  vec2 g=(s-vec2(right,top))/pitch; g.x+=${f(SHEET_WIDTH)}; ivec2 i=ivec2(floor(g));
  if (i.x<0||i.x>${SHEET_WIDTH - 1}||i.y<0||i.y>=rows) return vec2(0);
  vec2 q=abs(fract(g)-.5);
  return texelFetch(dots,ivec2(i.x,row+i.y),0).rg*step(max(q.x,q.y),.47);
}
vec2 bar(bool inside, int cell, int k, float trace) { if (!inside) return vec2(0); vec2 l=texelFetch(dots,ivec2(cell,16+k),0).rg; return vec2(trace+(1.-trace-.1*fract(float(cell*5+k*3)*.618))*l.x,l.y); }  // no two of them get quite as dark
// How dark the liquid crystal is at a point: 1 a lit segment, a trace where one could be. And how much it has changed.
vec2 crystal(vec2 p) {
  vec2 s=vec2(p.x/${f(MM)}+${f(SHEET.width / 2)},${f(SHEET.height / 2)}-p.y/${f(MM)});
  vec2 ink=max(sheetDots(s,${f(ENTRY.right)},${f(ENTRY.y)},${f(ENTRY.dot)},0,8),sheetDots(s,${f(ANSWER.right)},${f(ANSWER.y + ANSWER.height - 1)}-8.*wordSize,wordSize,8,8));
  // The caret, or what is selected: a line of dots under the entry.
  ink=max(ink,sheetDots(s,${f(ENTRY.right)},${f(ENTRY.y + 8.5 * ENTRY.dot)},${f(ENTRY.dot)},${LINE},1));
  float x=(s.x-${f(ANSWER.right - ANSWER.cells * ANSWER.width)})/${f(ANSWER.width)}; int i=int(floor(x));
  if (i>=0&&i<${ANSWER.cells}) {
    vec2 q=vec2(fract(x)*19.4-1.9,(s.y-${f(ANSWER.y)})/${f(ANSWER.height / 28)}-1.); q.x+=q.y*.105-1.4;
    // A segment that is off is as good as clear. Only here and there, where the glass is filled a little thicker, one could guess it.
    float trace=.026*smoothstep(.15,.9,sin(p.x*.21+2.3)*sin(p.x*.083-p.y*.13+.4));
    if (q.y>0.&&q.y<26.) {
      float a=abs(q.x-8.), e=5.6-a, m=abs(q.y-13.), t=min(q.y,26.-q.y); bool upper=q.y<13., left=q.x<8.;
      ink=max(ink,bar(t<2.9&&a<5.25-t,i,upper?0:3,trace));
      ink=max(ink,bar(m<1.45&&a<4.-m,i,6,trace));
      ink=max(ink,bar(e>0.&&e<2.9&&t>e+.7&&m>.45+abs(e-1.45),i,left?(upper?5:4):(upper?1:2),trace));
      // An arrow as tall as the lower half of the digits, for those that are out of sight.
      float h=.65625*13.6-abs(q.y-19.7);
      ink=max(ink,max(bar(q.x>4.&&.65625*q.x<h,${ARROWS}+i,0,0.),bar(q.x<12.&&.65625*(16.-q.x)<h,${ARROWS}+i,1,0.)));
    }
    ink=max(ink,bar(length(q-vec2(16.1,24.6))<1.45,i,7,trace));
  }
  vec2 q=vec2(${f(ANSWER.right + 6.2)}-s.x,abs(s.y-${f(ANSWER.y + ANSWER.height / 2 + 0.5)})); if (q.x>0.&&q.x<3.2&&q.y<q.x) ink=max(ink,texelFetch(dots,ivec2(${ANSWER.cells},16),0).rg);
  return ink*vec2(inkLevel,1);
}

const float RIM[2]=float[](${f(8 * MM)},${f(3 * MM)});  // the corners of the display's glass and of the cells'
// It is cast and not ground: it bends towards its edges, and lies in shallow waves that nobody sees until a straight line is mirrored in them.
vec3 glassSlope(vec2 q, vec4 c, float r, float e) {
  float k=clamp(1.-(e-.07)/.3,0.,1.); vec2 waves=vec2(sin(q.y*.43+q.x*.13+1.)+.6*sin(q.x*.37-q.y*.21),sin(q.x*.29+.9*sin(q.y*.17)+2.)+.6*sin(q.y*.61+q.x*.19));
  vec2 far=q/c.zw, bow=far*far; bow*=bow*far;  // towards its rim it bows, with no fold where two rims are equally near
  return normalize(vec3(away(q,c.zw,r)*k*1.1+.006*bow+.0013*waves+q*vec2(.0004,.0011)-(r<1.?vec2(.034,-.006):vec2(0)),1));
}
// What the glass mirrors at p, and how much of it: a formula without chance.
vec4 mirrored(vec3 p, vec3 d, vec3 n, bool display, vec3 at, vec3 along, vec2 half_, vec3 strength, vec3 room_, vec3 desk_, float through_) {
  float dull=caseAt(p.xy).third;
  vec3 m=reflect(d,n); float fr=.04+.96*glancing(-dot(d,n));
  // Of the room above, one part is light and the next dark; none of it has an edge, and far off, where the bent rim of the glass shows it, it runs together.
  vec2 up=(p.xy+m.xy/max(m.z,.1)*1500.)*.004;
  return vec4(around(m,desk_,room_,along)*(1.+.8*smoothstep(.1,.4,m.z)*sin(up.x+.6*sin(up.y*1.3))*sin(up.y*.8+1.))+strength*(panes(p,m,.004,at,along,half_)+through_*roof(p,m,0.)*(1.-.8*dull)*(display?glare.z:.4))*(1.-.5*dull),fr);
}
vec4 mirrored(vec3 p, vec3 d, vec3 n, bool display) { return mirrored(p,d,n,display,wall,sill,halfWindow,sky,room,desk,1.); }

// Foil and glass are not parallel: to the right the shadows of the digits lie further off.
float gapAt(vec2 b) { return (SEGMENTS-REFLECTOR)*(1.+.22*(b.x-LCD.x)/LCD.z); }

vec3 throughGlass(Hit hit, vec3 p, vec3 d, vec3 l, vec3 w, vec3 fromLamp, vec3 fromWindow) {
  bool display=hit.what==ON_GLASS;
  vec4 c=display?DISPLAY:SOLAR; float r=RIM[display?0:1];
  vec2 q=p.xy-c.xy; float e=-slab(q,c.zw,r);
  if (e<.07) return vec3(.004);  // the crack around the window
  vec3 n=glassSlope(q,c,r,e);
  float a=2.*PI*rnd(4).x, z=rnd(4).y; vec3 u=vec3(sqrt(z)*vec2(cos(a),sin(a)),sqrt(1.-z));
  vec3 fromRoom=ambient(vec3(0,0,1),desk), back=-d, col;
  // The black is printed on the underside and ends a little before the edge. Beside it one looks through the thickness of the glass at the wall of the case.
  float print_=-slab(q-under(back,GLASS-MASK),c.zw,r);
  if (display) {
    vec2 m=p.xy-under(back,GLASS-MASK);
    float inside=slab(m-LCD.xy,LCD.zw,${f(2 * MM)});
    if (print_<.24) col=SHELL*vec3(.2,.24,.22)*(fromLamp+fromWindow+fromRoom)*(1.-.75*smoothstep(.0,.24,.24-print_));
    else if (inside>0.) col=vec3(.018,.018,.0175)*(1.+.14*grainAt(m,.7).b-.3*m.x/LCD.z)*(fromLamp+fromWindow+fromRoom);
    else {
      vec2 s=p.xy-under(back,GLASS-SEGMENTS), b=p.xy-under(back,GLASS-REFLECTOR), k=rnd(5);
      k=(.12+.5*k.x*k.x*k.x)*sqrt(k.x)*vec2(cos(2.*PI*k.y),sin(2.*PI*k.y));  // light spreads in the skin before it comes back
      vec4 skin=grainAt(b,1.3); float sinks=rnd(6).x; sinks=.8+(.75+.25*skin.b)*sinks*sinks;  // and it comes back from here and there in it, not from one depth: a low light has gone far aside by then
      // The film lets some colours through better, not the same ones everywhere.
      float lies=(b.x-LCD.x)/LCD.z; vec3 dims=mix(vec3(.4,.52,.63),vec3(.45,.6,.46),.5+.5*lies);
      vec2 turned_=vec2(b.x*.8-b.y*.6,b.x*.6+b.y*.8); vec4 g=grainAt(b,.021), h=grainAt(turned_,.047);  // turned, so that no pattern comes back
      vec2 tooth=.028*g.rg+.022*h.rg;
      vec3 light=vec3(0);
      for (int i=0;i<3;i++) {
        vec3 v=i==0?l:i==1?w:u;
        if (slab(b+under(v,MASK-REFLECTOR)-LCD.xy,LCD.zw,${f(2 * MM)})<0.) light+=(i==0?fromLamp*(1.+dot(tooth,l.xy)):i==1?fromWindow:fromRoom)*(1.-dims*(1.-.1*max(skin.a,0.))*crystal(b+k+under(v,gapAt(b)*sinks)).x);
      }
      // The reflector is foil under a skin of paint: a fine cloudy tooth, which a low light brings out.
      col=vec3(.385,.418,.285)*(1.+.04*g.a+.018*h.b)*mix(vec3(1),vec3(1.03,1.,.88),.5-.4*lies)*light;
      // The film that makes the digits dark was cut a little too small and lies askew: at the left and below the foil is bare.
      vec2 film=s-LCD.xy+LCD.zw; film+=vec2(.011*film.y-.62,.006*film.x-.34); float bare=min(film.x,film.y);
      col*=mix(vec3(1.16,1.13,1.2),vec3(1),smoothstep(-.03,.03,bare))*(1.-.22*exp(-bare*bare/.004));
      col*=1.-.2*exp(inside/1.3)-.1*exp(inside/6.);  // the deep rim keeps light away from the edges
      col=mix(col,vec3(.009,.013,.021)*(fromLamp+fromWindow+fromRoom),crystal(s).x*(.90-.03*lies));
      // Where it has had a knock the liquid has run out: a dark cloud in the corner, with a violet edge. It stays clear of every digit.
      vec2 burst=s-LCD.xy+LCD.zw; float ran_=length(burst*vec2(1.,1.25))-2.3-.22*sin(atan(burst.y,burst.x)*5.+1.)-.07*sin(atan(burst.y,burst.x)*11.);
      col=mix(col,mix(vec3(.05,.03,.075),vec3(.008),1.-smoothstep(-.9,.1,ran_))*(fromLamp+fromWindow+fromRoom),.93*(1.-smoothstep(-.3,.45,ran_)));
    }
  } else {
    vec2 b=p.xy-under(back,.55)-SOLAR.xy; float x=(b.x+${f(56.25 * MM)})/${f(28.5 * MM)}, i=floor(x), g=${f(14.1 * MM)}-abs(fract(x)*${f(28.5 * MM)}-${f(14.1 * MM)}), v=${f(12 * MM)}-abs(b.y);
    vec3 all=fromLamp+fromWindow+fromRoom; vec4 h=grainAt(b,.6);
    // A film as thin as a wave of light on glass: brown from one side and violet from the other, no cell quite like the next, and a hair of nothing between two.
    float turn=.5+.5*sin(back.x*17.+back.y*9.+.3*b.y+.9*i-4.6+.4*h.b+.5*b.x/(1.+abs(b.x))); turn*=turn*(3.-2.*turn);
    vec3 film=mix(vec3(.062,.034,.026),vec3(.036,.026,.037),turn)*(1.+.05*h.a);
    col=mix(vec3(.02,.016,.015),film*(.62*all+1.3*room),i<0.||i>3.?0.:smoothstep(-.03,.05,min(g,v)));
  }
  vec4 mirror=mirrored(p,normalize(p-eye),n,display);  // from the middle of the lens: its edge stays sharp
  Skin worn=caseAt(p.xy); vec3 all_=fromLamp+fromWindow+fromRoom;
  col=mix(col,worn.col*all_,worn.third);  // decades of sleeves have made it milky, and at the frame lies grime
  // A scratch is a groove: it throws the light back only to those who see it across from where the light comes, and else hardly shows.
  vec2 runs=worn.slope*1.2; float deep=min(length(runs),.5);
  if (deep>.004) for (int i=0;i<2;i++) {
    vec2 h=normalize((i==0?l:w)+back).xy; float along_=.5*(dot(h,h)+dot(runs,vec2(h.x*h.x-h.y*h.y,2.*h.x*h.y))/deep);
    col+=deep*(i==0?3.*fromLamp:1.6*fromWindow)*exp(-along_/.012);
  }
  col+=.3*deep*all_;
  return col*(1.-mirror.a)*.96+mirror.rgb*mirror.a;
}

// What a surface sends back of light from l, scattered and mirrored; wide: how large the light is, as an angle.
vec3 answers(Surface s, vec3 back, vec3 l, float wide) {
  float nl=dot(s.n,l), nv=dot(s.n,back); vec3 bent=max(nl+s.soft,0.)/((1.+s.soft)*(1.+s.soft));
  if (bent.r<=0.) return vec3(0);
  float a=s.rough*s.rough, fr=s.gloss+(1.-s.gloss)*glancing(nv)*(1.-s.rough)*(1.-s.rough), up=step(0.,min(nl,dot(s.g,l))); nl=max(nl,.001);
  vec3 h=normalize(l+back); float w=a+wide*.6, nh=dot(s.n,h), k=nh*nh*(w*w-1.)+1.;
  float shiny=s.gloss+(1.-s.gloss)*glancing(dot(h,back));
  return s.col*(1.-fr)*bent+up*nl*min(shiny*w*w/(k*k*4.*max(nv*nl,.05)),40.);
}

// ---- one ray from the camera

// What a sheet of thin paper lets through: a sixth of the light, warmer than it came.
const vec3 SHEER=vec3(.19,.165,.115);

vec3 radiance(vec3 o, vec3 d) {
  Hit hit; vec3 p, q, l, w, direct, back=-d, start=o, to=d, left=vec3(1); int what, own, on=NOTHING, key=-1; bool glass;
  Surface s=Surface(vec3(0,0,1),vec3(0,0,1),vec3(0),vec3(0),1.,0.);
  // How much of the lamp, of the window, and of the lamp from behind a sheet of paper gets here: all, none, or what comes through the tape.
  vec3 gets[3]=vec3[](vec3(0),vec3(0),vec3(0));
  // First what the eye meets, then whether it is seen from each of these.
  for (int i=-1,n=0;n<6;n++) {
    Hit h=meet(start,to,on,key);
    if (i<0) {
      if (h.what==NOTHING) return room;
      hit=h; q=p=o+d*h.t; what=h.what; own=h.key; glass=what==ON_GLASS||what==ON_CELLS;
      if (!glass) { s=look(hit,p); q+=s.g*.006; if (dot(s.n,d)>-.02) s.n=normalize(s.n-d*(dot(s.n,d)+.02)); }
      l=toLamp(q,rnd(2)); w=toWindow(q,rnd(3)); direct=glass?vec3(1):answers(s,back,l,lampSize.y);
    }
    else if (h.what==NOTHING) gets[i]=left;
    else if (h.what==ON_PAPER&&i<2&&left.r==1.) { left=SHEER; start+=to*(h.t+.05); on=ON_PAPER; key=-1; continue; }
    for (i++;i<3;i++) if (i==0?direct.r+direct.g>0.:i==1?dot(s.g,w)>0.:what==ON_PAPER&&dot(s.g,l)<0.) break;
    if (i>2) break;
    start=i==2?p-s.g*.006:q; to=i==1?w:l; left=vec3(1); on=what; key=own;
  }
  if (glass) return throughGlass(hit,p,d,l,w,gets[0]*lampLight(p,l)*max(l.z,0.),gets[1]*windowLight(p,s.n));
  float nv=dot(s.n,back);
  float a=s.rough*s.rough, fr=s.gloss+(1.-s.gloss)*glancing(nv)*(1.-s.rough)*(1.-s.rough);
  vec3 col=s.col*(1.-fr);
  if (what==ON_DESK) { vec2 left_=foot(p.xy,gets[0].g); col*=left_.x; fr*=left_.x; direct*=left_.y; }
  vec3 low=below(what,p,s.n,vec2(.5)), sum=col*ambient(s.n,low);

  sum+=gets[0]*lampLight(q,l)*direct+gets[1]*col*windowLight(q,s.n);
  // Paper that has lifted is lit from behind as well: by the desk, as far in from its edges as it has lifted, and by the sun if it leans away from it.
  if (what==ON_PAPER) {
    float in_=max(min(PAPER-abs(p.x),cut(p.x)-p.y+BODY.y),0.); sum+=.6*col*SHEER*low*exp(-in_/(.7*p.z+.05))*smoothstep(0.,5.,p.y-BODY.y);
    sum-=gets[2]*col*SHEER*lampLight(p,l)*min(dot(s.g,l),0.);
  }

  // One ray goes on, as what the surface scatters or as what it mirrors. The desk and the paper are so dull that nobody sees what stands beside them in their
  // gloss, only whether it hides the window; and what is finer than a hair does not turn it.
  float gloss=what==ON_DESK||what==ON_PAPER?0.:.25;
  vec3 m=reflect(d,gloss>0.?s.n:normalize(s.n+2.*s.g)), mirror=sky*(panes(q,m,max(a*1.15,.004))*(gloss>0.?vec3(1):gets[1])+roof(q,m,a*1.15))+around(m,low);
  vec2 r=rnd(4); bool shiny=r.x<gloss; r.x=shiny?r.x/gloss:(r.x-gloss)/(1.-gloss);
  vec3 v=scatter(s.n,shiny?vec2(r.x,r.y*a*a/(1.+(a*a-1.)*r.y)):r);  // for a mirror: the way its small faces lie (GGX)
  if (shiny) v=reflect(d,v);
  if (dot(v,s.g)>0.) sum+=(shiny?vec3(fr/gloss):col/(1.-gloss))*beyond(q,v,shiny?mirror:around(v,low),what,own);
  return sum+mirror*fr;
}

// One sample of this pixel.
vec3 seen() {
  ago=fract(moment+texelFetch(spread,(ivec2(gl_FragCoord.xy)+ivec2(29,11))&63,0).b);
  luck=uvec2(gl_FragCoord.xy)*uvec2(73856093u,19349663u)+floatBitsToUint(chance[0]);
  vec2 j=rnd(0); j=mix(1.-sqrt(2.-2.*j),sqrt(2.*j)-1.,step(j,vec2(.5)));  // a tent over the pixel and half of its neighbours
  vec3 at=vec3(view.xy+along(gl_FragCoord.xy+j*.9-size*.5)*view.z,TOP), from=eye;
  // In focus is the top of the calculator. Beside it that surface curves away from the lens, as it does in every simple one, so the far desk is soft.
  float beside=max(slab(at.xy,BODY+14.,CORNER+14.),0.); vec3 sharp=from+(at-from)*(1.+(beside*beside*.0025)/(from.z-TOP));
  vec2 r=rnd(1); from.xy+=lens*sqrt(r.x)*vec2(cos(2.*PI*r.y),sin(2.*PI*r.y));
  vec3 c=radiance(from,normalize(sharp-from)+vec3(1e-6,1.3e-6,0));
  return c==c?min(c,vec3(60)):vec3(0);
}
`;
