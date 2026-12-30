// The shader's first half: every shape as a formula, and where a ray meets it.
import { CELLS, DEPTH, DISPLAY, GRID, LCD, MM, SHEET, SLOT, SOLAR, TAPE, TURN, keyRect, solid } from "./layout.ts";
import { padded, some } from "./legends.ts";
import { BENT, CUP, INSIDE, KEY_TOP, LEANS, LIP, TAPE_PIECE, TAPE_PIECES, f } from "./measures.ts";

const vec = (...n: number[]): string => `vec${n.length}(${n.map(f).join(",")})`;
const display = solid(DISPLAY), lcd = solid(LCD), solar = solid(SOLAR), slot = solid(SLOT);

const RISE = LEANS.side + 0.42;
/** Where the round edge of the lid ends and its flat top begins, inside the sheet. */
export const FLAT = DEPTH.shell.lid * (DEPTH.top - DEPTH.seam) - DEPTH.shell.seam + DEPTH.edge * Math.hypot(1, DEPTH.shell.lid);
const WALL = Math.hypot(1, DEPTH.shell.tub);
/** How far beyond the sheet the case reaches where it is widest: low down, where its tub begins to turn in. */
export const OUT = DEPTH.shell.seam + DEPTH.shell.tub * (DEPTH.seam - DEPTH.foot - DEPTH.base) + DEPTH.base * (Math.hypot(WALL, DEPTH.shell.tub) - WALL);

/** From -0.5 to 0.5 as well, but nearer to the ends: most keys sit clearly to one side. */
const aside = (id: number, what: number): number => { const v = some(id, what); return Math.sign(v) * Math.sqrt(Math.abs(v) / 2); };
const REST = CELLS.map((name, id) => {
  const c = solid(keyRect(name)), hold = Math.min(1, solid({ ...GRID, x: 0, y: 0 }).h / Math.max(c.w, c.h));  // a long key is held straighter by its opening
  return [
    c.x + 0.4 * some(id, 0), c.y + 0.4 * some(id, 1), DEPTH.top + DEPTH.key + 0.11 * aside(id, 4), 0.034 * hold * some(id, 5),
    0.05 * hold * aside(id, 2), 0.05 * hold * aside(id, 3), DEPTH.dish * (1 + 1.1 * some(id, 6)), 0.13 * some(id, 11),
    ...padded(id),
  ];
});
/**
 * How every key sits, for the shader: its middle, its height and how far it is turned; how it leans, how deep its hollow is and how dull it is; where its legend
 * is printed beside the middle, how far that is turned, and how much heavier it is than drawn. No two keys of a cheap calculator are alike: each has
 * its play in the opening, up to two tenths of a millimetre to the side, a degree turned and a degree and a half leaning, some hundredths of a millimetre in
 * height, and is polished more or less by use.
 * press: how far each is down, 0 to 1, and how far it leans under the finger, as slopes towards x and y.
 */
export function capsOf(press: ArrayLike<number>): Float32Array {
  const out = new Float32Array(REST.flat());
  for (let i = 0; i < REST.length; i++) { out[i * 12 + 2]! -= press[i * 3]! * DEPTH.travel; out[i * 12 + 4]! += press[i * 3 + 1]!; out[i * 12 + 5]! += press[i * 3 + 2]!; }
  return out;
}

export const SHAPES = /* glsl */ `
const float FAR=1e6, TOP=${f(DEPTH.top)}, FOOT=${f(DEPTH.foot)}, SEAM=${f(DEPTH.seam)}, LID=${f((SHEET.height / 2 - 28.5) * MM)}, CORNER=${f(DEPTH.corner)};
// The case beyond the sheet: how far out its seam is, and all of it; and how far inside the sheet its flat top begins.
const float SEAM_OUT=${f(DEPTH.shell.seam)}, OUT=${f(OUT)}, FLAT=${f(FLAT)};
const float KEY=${f(DEPTH.key)}, TRAVEL=${f(DEPTH.travel)}, WELL=${f(DEPTH.well)}, GAP=${f(DEPTH.gap)}, ROLL=${f(DEPTH.roll)}, KEY_CORNER=${f(DEPTH.keyCorner)};
// How far the walls of a key lean above the case, a millimetre up: by so much half its size shrinks there, and its middle goes back.
const vec2 TAPER=${vec(DEPTH.skirt.side, (DEPTH.skirt.back + DEPTH.skirt.front) / 2)}; const float BACKWARD=${f((DEPTH.skirt.front - DEPTH.skirt.back) / 2)};
// So the top is less on each side than the key's place, and its middle lies further back.
const vec2 KEY_LESS=${vec(...KEY_TOP.less)}; const float KEY_BACK=${f(KEY_TOP.back)}, KEY_FOOT=${f(DEPTH.keyFoot)};
const float GLASS=TOP-${f(DEPTH.glass)}, MASK=TOP-${f(DEPTH.mask)}, SEGMENTS=TOP-${f(DEPTH.segments)}, REFLECTOR=TOP-${f(DEPTH.reflector)};
const vec2 BODY=${vec(SHEET.width / 2 * MM, SHEET.height / 2 * MM)};
const vec4 DISPLAY=${vec(display.x, display.y, display.w, display.h)}, LCD=${vec(lcd.x, lcd.y, lcd.w, lcd.h)}, SOLAR=${vec(solar.x, solar.y, solar.w, solar.h)}, SLOT=${vec(slot.x, slot.y, slot.w, slot.h)};
const vec2 PAD=${vec((GRID.x - (GRID.stepX - GRID.width) / 2 - SHEET.width / 2) * MM, (SHEET.height / 2 - GRID.y + (GRID.stepY - GRID.height) / 2) * MM)};
const vec2 STEP=${vec(GRID.stepX * MM, GRID.stepY * MM)}, CAP=${vec(GRID.width / 2 * MM, GRID.height / 2 * MM)};
const float PAPER=${f(TAPE.width / 2 * MM)}, PIECE=${f(TAPE_PIECE)}, LIP=${f(LIP)}, INSIDE=${f(INSIDE)}, DROP=${f(DEPTH.slot + 0.2)};
// No part of a key is further above the height of its middle.
const float RISE=${f(RISE)};
const int NOTHING=0, ON_DESK=1, ON_PAPER=2, ON_BODY=3, IN_WELL=4, ON_KEY=5, ON_GLASS=6, ON_CELLS=7;

uniform vec4 caps[60];  // three for each key: see capsOf() and capOf()
// A key that moves is blurred by the way it makes from one picture to the next, as for a camera or an eye: how much higher it was a picture ago and how
// much more it leaned, and which moment is seen, 0 for now and 1 for a picture ago.
uniform vec3 came[20];
float ago=0.;
uniform float bend[${TAPE_PIECES + 2}], tapeEnd, tapeTop;
uniform vec3 feed;  // the tape: how much of a line it has still to come out, the number of its newest line, and how far it has come in all

// From millimetres of the picture to millimetres along the edges of the calculator, which lies turned, and back.
const vec2 TURN=vec2(${f(Math.cos(TURN))},${f(Math.sin(TURN))});
vec2 along(vec2 v) { return vec2(v.x*TURN.x+v.y*TURN.y,v.y*TURN.x-v.x*TURN.y); }
vec2 laid(vec2 v) { return vec2(v.x*TURN.x-v.y*TURN.y,v.x*TURN.y+v.y*TURN.x); }

struct Hit { float t; int what, key; };

// Distance to a rectangle with round corners, negative inside, and the direction in which it grows.
float slab(vec2 p, vec2 h, float r) { vec2 q=abs(p)-h+r; return min(max(q.x,q.y),0.)+length(max(q,0.))-r; }
vec2 away(vec2 p, vec2 h, float r) {
  vec2 q=abs(p)-h+r, s=vec2(p.x<0.?-1.:1.,p.y<0.?-1.:1.), m=max(q,0.);
  return s*(m.x+m.y>0. ? normalize(m) : q.x>q.y ? vec2(1,0) : vec2(0,1));
}
// How far a ray that starts inside such a rectangle runs before it leaves.
float leave(vec2 p, vec2 d, vec2 h, float r) {
  vec2 s=vec2(d.x<0.?-1.:1.,d.y<0.?-1.:1.), t=(s*h-p)/d;
  float e=min(t.x,t.y);
  vec2 q=p+d*e, c=(h-r)*vec2(q.x<0.?-1.:1.,q.y<0.?-1.:1.);
  if (abs(q.x)>h.x-r && abs(q.y)>h.y-r) {
    vec2 m=p-c; float a=dot(d,d), b=dot(m,d), g=b*b-a*(dot(m,m)-r*r);
    if (g>0.) e=min(e,(sqrt(g)-b)/a);
  }
  return max(e,0.);
}

const float MIDDLE=(TOP+FOOT)*.5, HALF=(TOP-FOOT)*.5;
// How the case grows away from a point, and in w how far the point is from it: walls that lean, and more above the seam than below it, and two round edges.
vec4 caseAt(vec3 p) {
  vec2 lean=p.z>SEAM?${vec(DEPTH.shell.lid, 1 / Math.hypot(1, DEPTH.shell.lid))}:${vec(DEPTH.shell.tub, 1 / Math.hypot(1, DEPTH.shell.tub))}, q=abs(p.xy)-BODY+CORNER, m=max(q,0.); float round_=length(m);
  float a=(min(max(q.x,q.y),0.)+round_-CORNER-SEAM_OUT+lean.x*(p.z-SEAM))*lean.y, b=abs(p.z-MIDDLE)-HALF, r=p.z>MIDDLE?${f(DEPTH.edge)}:${f(DEPTH.base)};
  vec2 c=max(vec2(a,b)+r,0.); float edge=length(c);
  vec3 side=vec3((round_>0.?m/round_:q.x>q.y?vec2(1,0):vec2(0,1))*vec2(p.x<0.?-1.:1.,p.y<0.?-1.:1.),lean.x)*lean.y, up=vec3(0,0,p.z>MIDDLE?1:-1);
  return vec4(c.x>0.&&c.y>0. ? (side*c.x+up*c.y)/edge : a>b ? side : up,min(max(a,b)+r,0.)+edge-r);
}
float body(vec3 p) { return caseAt(p).w; }
// What is left on the boards of the light from around, and of the sun, close to where the case stands: a line that stays dark, out of the gap beneath it and
// from the dirt that no cloth gets at. In the shadow it is as wide as a finger's edge, where the sun gets to the foot as thin as a hair.
vec2 foot(vec2 p, float lit) { float k=exp(-max(slab(p,BODY,CORNER)-OUT,0.)/1.2); return 1.-vec2(.76*(1.-.5*lit)*k,.75*k*k*k); }
vec3 bodySlope(vec3 p) { return normalize(caseAt(p).xyz); }

// The keypad by arithmetic: a cell of the grid, then the key that covers it. Cells are counted from the top left.
int keyOf(ivec2 cell, out vec4 cap) {
  cap=vec4(PAD.x+(float(cell.x)+.5)*STEP.x,PAD.y-(float(cell.y)+.5)*STEP.y,CAP);
  int id=cell.y*5+cell.x;
  if (cell.y==3 && cell.x<2) { cap.x=PAD.x+STEP.x; cap.z=CAP.x+STEP.x*.5; id=15; }
  if (cell.y>1 && cell.x>2) { cap.y=PAD.y-3.*STEP.y; cap.w=CAP.y+STEP.y*.5; id=10+cell.x; }
  return id;
}
// How much each key has been used, from the top left: fingers polish the middle of the plastic.
const float USED[20]=float[](.25,.2,.25,.15,.45, .3,1.,.25,.25,.35, .5,.45,.3,.85,1., .9,.9,.35,.85,1.);
// A key as it sits in its opening: its middle, half its size, how it leans, how high it is, how far it is turned, how deep its hollow is, and how round its
// edge is: at the front and at the back, and how much more to the right than to the left. No two are worn alike.
struct Cap { vec2 at, size, lean; float top, turn, hollow; vec3 edge; };
Cap capOf(int id) {
  vec4 a=caps[id*3], b=caps[id*3+1]; vec3 c=came[id]*ago;
  return Cap(a.xy,id==15?vec2(CAP.x+STEP.x*.5,CAP.y):id==13||id==14?vec2(CAP.x,CAP.y+STEP.y*.5):CAP,b.xy+c.yz,a.z+c.x,a.w,b.z,vec3(${f(DEPTH.keyEdge.front)},${f(DEPTH.keyEdge.back)},0)+(fract(vec3(.618,.755,.57)*float(id)+vec3(.1,.6,.3))-.5)*vec3(.26,.14,.7));
}
vec2 turned(vec2 v, float by) { return v+by*vec2(-v.y,v.x); }
// How a key grows away from a point that counts from its middle, and in w how far the point is from it.
vec4 capAt(vec3 p, Cap k) {
  // Above the case the walls lean, so the top is smaller than the foot and lies further back. All of it leans as one piece when the key does.
  float high=p.z-k.top+dot(p.xy,k.lean), up_=max(high+KEY,0.); vec2 q=turned(p.xy,k.turn)-vec2(0,BACKWARD*up_), e=abs(q)-k.size-KEY_FOOT+TAPER*up_+KEY_CORNER, m=max(e,0.);
  vec2 v=p.xy-vec2(0,KEY_BACK), top=k.size-KEY_LESS, u=clamp(v/top,-1.,1.), w=1.-u*u; float round_=length(m);
  float a=min(max(e.x,e.y),0.)+round_-KEY_CORNER, b=high+k.hollow*(w.x*w.y-.12), r=mix(k.edge.x,k.edge.y,.5+.5*u.y)*(1.+k.edge.z*u.x);
  vec2 out_=round_>0. ? m/round_ : e.x>e.y ? vec2(1,0) : vec2(0,1); out_*=vec2(q.x<0.?-1.:1.,q.y<0.?-1.:1.);
  float lean=up_>0.?dot(abs(out_),TAPER)-out_.y*BACKWARD:0., long_=inversesqrt(1.+lean*lean); a*=long_;
  vec2 c=max(vec2(a,b)+r,0.); float edge=length(c);
  vec3 side=vec3(turned(out_,-k.turn)+lean*k.lean,lean)*long_, up=vec3(-2.*k.hollow*u/top*w.yx+k.lean,1);  // as good as one long
  return vec4(c.x>0.&&c.y>0. ? (side*c.x+up*c.y)/edge : a>b ? side : up,min(max(a,b)+r,0.)+edge-r);
}
vec3 capSlope(vec3 p, Cap k) { return normalize(capAt(p,k).xyz); }

float meetKey(vec3 o, vec3 d, vec3 inv, int id, float end) {
  Cap c=capOf(id);
  vec3 h=vec3(c.size+.36,0), a=(vec3(c.at-h.xy,TOP-WELL)-o)*inv, b=(vec3(c.at+h.xy,c.top+RISE)-o)*inv, lo=min(a,b), hi=max(a,b);
  float t=max(max(lo.x,lo.y),max(lo.z,0.)), e=min(min(hi.x,hi.y),min(hi.z,end));
  if (t>e) return FAR;
  float s=1.;
  // The distance to a round solid bends one way only along a ray, so a few steps down its slope end on the surface.
  for (int i=0;i<7;i++) {
    vec4 near=capAt(o+d*t-vec3(c.at,0),c); s=near.w;
    if (abs(s)<.001) return t;
    float k=dot(near.xyz,d);
    if (k>-1e-4) return FAR;
    t-=s/k;
    if (t>e) return FAR;
  }
  return s<.02 ? t : FAR;
}

// Walks over the cells of the keypad that lie under the ray.
void meetKeys(vec3 o, vec3 d, vec3 inv, int own, inout Hit hit) {
  vec3 a=(vec3(PAD.x,PAD.y-4.*STEP.y,TOP-WELL)-o)*inv, b=(vec3(PAD.x+5.*STEP.x,PAD.y,TOP+KEY+RISE)-o)*inv, lo=min(a,b), hi=max(a,b);
  float t=max(max(lo.x,lo.y),max(lo.z,0.)), e=min(min(hi.x,hi.y),min(hi.z,hit.t));
  if (t>e) return;
  vec2 g=vec2(o.x+d.x*t-PAD.x,PAD.y-o.y-d.y*t)/STEP;
  ivec2 cell=clamp(ivec2(floor(g)),ivec2(0),ivec2(4,3)), go=ivec2(d.x<0.?-1:1,d.y<0.?1:-1);
  vec2 wide=STEP*abs(inv.xy), next=t+wide*vec2(go.x>0?float(cell.x+1)-g.x:g.x-float(cell.x),go.y>0?float(cell.y+1)-g.y:g.y-float(cell.y));
  int last=-1;
  for (int i=0;i<9;i++) {
    vec4 c; int id=keyOf(cell,c);
    if (id!=last && id!=own) {
      float k=meetKey(o,d,inv,id,hit.t);
      if (k<hit.t) { hit=Hit(k,ON_KEY,id); return; }
    }
    last=id;
    if (next.x<next.y) { t=next.x; next.x+=wide.x; cell.x+=go.x; } else { t=next.y; next.y+=wide.y; cell.y+=go.y; }
    if (t>e || cell.x<0 || cell.x>4 || cell.y<0 || cell.y>3) return;
  }
}

// The openings in the top of the body: which one a point is in or nearest to, as centre and half size, with its corner and its floor.
int opening(vec2 p, out vec4 c, out float r, out float ground) {
  if (p.y<PAD.y) {
    vec2 g=vec2(p.x-PAD.x,PAD.y-p.y)/STEP;
    keyOf(clamp(ivec2(floor(g)),ivec2(0),ivec2(4,3)),c); c.zw+=GAP; r=KEY_CORNER+GAP; ground=TOP-WELL;
    return IN_WELL;
  }
  if (p.y<SOLAR.y-SOLAR.w-2.) { c=DISPLAY; r=${f(8 * MM)}; ground=GLASS; return ON_GLASS; }
  if (p.y<${f((slot.y - slot.h + solar.y + solar.h) / 2)}) { c=SOLAR; r=${f(3 * MM)}; ground=GLASS; return ON_CELLS; }
  c=SLOT; r=.5; ground=TOP-${f(DEPTH.slot)};
  return IN_WELL;
}

// From a point inside an opening: out through the top, or against its wall or floor.
void within(vec3 o, vec3 d, float t, vec4 c, float r, float ground, int what, inout Hit hit) {
  vec3 p=o+d*t;
  float side=t+leave(p.xy-c.xy,d.xy,c.zw,r), end=((d.z<0.?ground:TOP)-o.z)/d.z;
  if (side<end) { if (side<hit.t) hit=Hit(side,IN_WELL,-1); }
  else if (d.z<0. && end<hit.t) hit=Hit(end,what,-1);
}

void meetCalculator(vec3 o, vec3 d, vec3 inv, int from, int own, inout Hit hit) {
  vec3 a=(vec3(-BODY-OUT,FOOT)-o)*inv, b=(vec3(BODY+OUT,TOP+KEY+RISE)-o)*inv, lo=min(a,b), hi=max(a,b);
  float t=max(max(lo.x,lo.y),max(lo.z,0.)), e=min(min(hi.x,hi.y),min(hi.z,hit.t));
  if (t>e) return;
  meetKeys(o,d,inv,own,hit);
  bool inside=o.z<TOP && (from>=IN_WELL || from==ON_PAPER && o.y<BODY.y-LIP);
  if (from==ON_BODY) return;  // it is nowhere hollow
  float lift=inside?0.:(TOP-o.z)*inv.z; vec2 above=o.xy+d.xy*lift;
  if (!inside && o.z>=TOP && (d.z>=0. || lift>hit.t)) return;
  if (inside || o.z>=TOP && slab(above,BODY,CORNER)<-FLAT) {
    vec4 c; float r, ground; int what=opening(above,c,r,ground);
    if (inside || slab(above-c.xy,c.zw,r)<0.) within(o,d,lift,c,r,ground,what,hit);
    else hit=Hit(lift,ON_BODY,-1);
    return;
  }
  a=(vec3(-BODY-OUT,FOOT)-o)*inv; b=(vec3(BODY+OUT,TOP)-o)*inv; lo=min(a,b); hi=max(a,b);
  t=max(max(lo.x,lo.y),max(lo.z,0.)); e=min(min(hi.x,hi.y),min(hi.z,hit.t));
  if (t>e) return;
  float s=1.;
  for (int i=0;i<8;i++) {
    vec4 near=caseAt(o+d*t); s=near.w;
    if (s<.001) break;
    float k=dot(near.xyz,d);
    if (k>-1e-4) return;
    t-=s/k;
    if (t>e) return;
  }
  if (s<.02) hit=Hit(t,ON_BODY,-1);
}

// The tape is a chain of parabolas, so each piece is a quadratic equation.
// Each reaches a hair over the next: a ray to just where they meet would fall between the two roundings and through the paper.
const float CUP=${f(CUP)}, TWIST=.00012, OVER=.0003;
// One of them: where it starts, how long it is, and its height (x*u+y)*u+z from 0 to 1. The one before the first climbs out of the slot onto the lip.
vec3 pieceOf(int i, out float y0, out float size) {
  int j=max(i,0); float k=bend[j], m=bend[j+1], n=bend[j+2]; vec3 q=vec3(.5*(k-2.*m+n),m-k,.5*(k+m));
  y0=BODY.y+(float(j)-1.)*PIECE; size=PIECE;
  if (i<0) {
    float u=1.-LIP/PIECE, high=(q.x*u+q.y)*u+q.z, lean=(2.*q.x*u+q.y)/PIECE; y0=BODY.y-INSIDE; size=INSIDE-LIP;
    q=vec3(-DROP,2.*DROP+lean*size,high-DROP-lean*size);
  }
  return q;
}
// How far inside the fold of the bent corner a point lies; before the fold it is less than nothing.
float cornerAt(vec2 p) { return dot(p-vec2(PAPER,BODY.y+tapeEnd),vec2(.62,.785))+${f(BENT.from)}; }
// What the bend adds to the height, and how steep it is there.
vec2 bentUp(float c) { c=max(c,0.); float s=min(c/${f(BENT.soft)},1.); return vec2(c<${f(BENT.soft)}?.5*s*c:c-${f(BENT.soft / 2)},s)*${f(BENT.slope)}; }
int pieceAt(float y) { y-=BODY.y; return y<-LIP ? -1 : clamp(int(floor(y/PIECE+1.)),0,${TAPE_PIECES - 1}); }
// The upper side of the paper at a point.
vec3 paperSlope(vec2 p) {
  float y0, size; vec3 q=pieceOf(pieceAt(p.y),y0,size);
  return normalize(vec3(vec2(-2.*CUP*p.x-TWIST*(p.y-BODY.y),-(2.*q.x*(p.y-y0)/size+q.y)/size-TWIST*p.x)-vec2(.62,.785)*bentUp(cornerAt(p)).y,1));
}
// Torn by hand along a bar with small teeth: most of the edge has followed them, one like the next but for a little. In two places the tear ran on by itself,
// further and further in, and then sprang back. ran: how far, at the last place that was asked for.
float torn(float k) { float v=fract(sin(k*12.9)*437.5); return v*v; }
float ran=0.;
float tear(float x) {
  float s=x/1.42+.05*sin(x*.83), k=floor(s), u=abs(2.*(s-k)-1.), a=(x+17.)/12., b=(21.-x)/8.;
  ran=a>0.&&a<1.?1.2*a*a*(1.-smoothstep(.88,1.,a)):b>0.&&b<1.?.7*b*sqrt(b)*(1.-smoothstep(.8,1.,b)):0.;
  float tooth=(.46+.16*torn(k+.3))*(.88+.2*sin(x*.53+.4)*sin(x*.17+1.))*u;
  return tapeEnd+.16-mix(tooth,.2+ran+.07*sin(x*3.7+1.)+.04*sin(x*8.3),min(ran*4.,1.))+.015*sin(x*9.)*sin(x*3.1)+.3*sin(x*.09+.8);
}
// The edge ends in fibres much thinner than a hair, longer where it was ripped, so that it is not quite there: some of what lies behind it can be seen.
float cut(float x) { float h=fract(sin(floor(x*31.)*78.233)*437.585), y; h*=h; h*=h; y=tear(x); return y-.03+(.12+.3*ran)*h*h; }

// The roll was cut by a knife that wandered a little, and its edges have been bumped and nicked since: how far in the edge is there, on the side of x. It is
// nowhere further in than TRIM.
const float TRIM=.78;
float trimmed(float x, float v) {
  float k=x<0.?2.7:0., at=(v+k*9.)/6.1, i=floor(at), h=torn(i+k), u=(at-i-.5)*4.;
  return .24+.14*sin(v*.071+k)+.05*sin(v*.23+k*2.)+.03*sin(v*.9+3.*sin(v*.31))+(h>.6?.32*h*exp(-u*u*(u<0.?22.:5.)):0.);
}

void meetPaper(vec3 o, vec3 d, vec3 inv, inout Hit hit) {
  if (tapeEnd<=0.) return;
  vec3 a=(vec3(-PAPER,BODY.y-INSIDE,0)-o)*inv, b=(vec3(PAPER,BODY.y+tapeEnd+.75,tapeTop)-o)*inv, lo=min(a,b), hi=max(a,b);
  float t=max(max(lo.x,lo.y),max(lo.z,0.)), e=min(min(hi.x,hi.y),min(hi.z,hit.t));
  if (t>e) return;
  // The bent corner is found from the sheet below it, which the ray may meet a little before it comes to the paper or after it has left it.
  const float BEFORE=${f(Math.ceil(BENT.slope * BENT.from))};
  int i=pieceAt(o.y+d.y*(t-BEFORE)), go=d.y<0.?-1:1;
  for (int j=0;j<${TAPE_PIECES + 1};j++) {
    float y0, size; vec3 k=pieceOf(i,y0,size);
    float u=(o.y-y0)/size, w=d.y/size, s=TWIST*(o.y-BODY.y), from=i==0?1.-LIP/PIECE:0.;
    float qa=k.x*w*w+CUP*d.x*d.x+TWIST*d.x*d.y, qb=2.*k.x*u*w+k.y*w+2.*CUP*o.x*d.x+s*d.x+TWIST*o.x*d.y-d.z, qc=(k.x*u+k.y)*u+k.z+(CUP*o.x+s)*o.x-o.z;
    float g=qb*qb-4.*qa*qc;
    if (g>=0.) {
      float q=-.5*(qb+(qb<0.?-1.:1.)*sqrt(g)), t1=qc/q, t2=abs(qa)>1e-9?q/qa:FAR;
      if (t1>t2) { float x=t1; t1=t2; t2=x; }
      for (int z=0;z<2;z++) {
        float x=z==0?t1:t2, v=u+w*x;
        if (v<from-OVER || v>1.+OVER) continue;
        // In the bent corner it is a little further to the paper, or less far.
        for (int n=0;n<3;n++) {
          vec2 p=o.xy+d.xy*x; float c=cornerAt(p), y=(p.y-y0)/size; if (c<=0.) break;
          vec2 b=bentUp(c), g=vec2(2.*CUP*p.x+TWIST*(p.y-BODY.y),(2.*k.x*y+k.y)/size+TWIST*p.x)+vec2(.62,.785)*b.y; float off=d.z-dot(g,d.xy); if (abs(off)<.05) break;
          x+=((k.x*y+k.y)*y+k.z+(CUP*p.x+TWIST*(p.y-BODY.y))*p.x+b.x-o.z-d.z*x)/off;
        }
        if (x>=t && x<=e) { vec2 p=o.xy+d.xy*x; float v=p.y-BODY.y; if (v<cut(p.x)&&abs(p.x)<PAPER-trimmed(p.x,v-feed.z)) { hit=Hit(x,ON_PAPER,-1); return; } }
      }
    }
    if ((y0+(go>0?size:from*size)-o.y)*inv.y>e+BEFORE) return;
    i+=go;
    if (i<-1 || i>${TAPE_PIECES - 1}) return;
  }
}

// The first thing a ray meets. It starts on something (from, and the key it belongs to), which it does not meet again.
// A card's compiler writes all of this out anew for every call, and that is most of its work. So whoever needs several rays asks in a loop.
Hit meet(vec3 o, vec3 d, int from, int own) {
  vec3 inv=1./d;
  Hit hit=Hit(FAR,NOTHING,-1);
  if (from!=ON_DESK && d.z<0.) hit=Hit(-o.z*inv.z,ON_DESK,-1);
  if (from!=ON_PAPER) meetPaper(o,d,inv,hit);
  meetCalculator(o,d,inv,from,own,hit);
  return hit;
}
`;
