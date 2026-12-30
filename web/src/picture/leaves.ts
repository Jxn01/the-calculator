// What the sun throws on the desk through the window: the shade of its bars and of a tree before it.
import { DEPTH, DISPLAY, GRID, MM, TAPE, solid } from "./layout.ts";
import { f } from "./measures.ts";

/** The shade is worked out once for a scene, into a small picture of this many dots each way that covers so much more than the window shows. */
export const SHADE_SIDE = 512, SHADE_ROOM = 1.16;

/** The twigs whose shade is seen, on the desk, in millimetres from its middle: from, to, bow, length of a leaf, blur, number of leaves. */
const TWIGS = [
  [-180, 66, -68, -6, -20, 34, 4, 12], [182, -30, 74, -82, -16, 30, 4.5, 10], [-108, -100, 4, -60, 10, 26, 5, 9],
];

const display = solid(DISPLAY), keys = solid({ x: GRID.x, y: GRID.y, width: 4 * GRID.stepX + GRID.width, height: 3 * GRID.stepY + GRID.height });
/** What has to be read lies in two boxes: the display with all the tape behind it, and the keys. Middle and half size, in millimetres. */
const READ = [display.x, display.y - display.h + 200, Math.max(display.w, (TAPE.width * MM) / 2), 200], KEYPAD = [keys.x, keys.y, keys.w, keys.h];

export const WINDOW = /* glsl */ `
uniform vec3 view;  // the middle of the picture at the height of the body's top, and millimetres in a pixel
uniform vec2 size, lampSize, halfWindow; uniform vec3 lamp, wall, sill; uniform float through;
float ramp(float x, float s) { float t=clamp(x/s*.5+.5,0.,1.); return t*t*(3.-2.*t); }
// The window as seen from p in direction d, blurred by an angle: 1 on the glass, 0 on the bars and beside it.
float panes(vec3 p, vec3 d, float blur, vec3 at, vec3 along, vec2 h) {
  vec3 n=vec3(-along.y,along.x,0); float c=dot(d,n);
  if (c<.03) return 0.;
  float t=dot(at-p,n)/c; vec3 q=p+d*t-at;
  vec2 w=vec2(dot(q,along),q.z); float s=blur*t+.5, b=9.;
  float x=ramp(w.x+h.x,s)-ramp(w.x-h.x,s)-ramp(w.x+b,s)+ramp(w.x-b,s), k=h.y/3.;
  float y=ramp(w.y+h.y,s)-ramp(w.y-h.y,s)-ramp(w.y+k+b,s)+ramp(w.y+k-b,s)-ramp(w.y-k+b,s)+ramp(w.y-k-b,s);
  return max(x,0.)*max(y,0.);
}
float panes(vec3 p, vec3 d, float blur) { return panes(p,d,blur,wall,sill,halfWindow); }`;

const TREE = /* glsl */ `
// The shade of a tree before the window: how much sun is left at p, and in which colour. A leaf that hangs near is a leaf, one far away only
// a soft spot, because through every gap the sun throws its own round picture. A formula, so it is as clean in the first picture as in the last.
uniform vec3 wind;  // where the breath of air has got to, in three phases that go round at their own pace; still air is 0
const vec3 LEAF=vec3(.055,.045,.012);  // what goes through a leaf
// The twigs: where each begins, where its tip is, how far it bows aside, how long its leaves are, how blurred its shade is and how many leaves it has.
const int TWIGS=${TWIGS.length};
const vec4 TWIG[TWIGS]=vec4[](${TWIGS.map((t) => `vec4(${t.slice(0, 4).map(f).join(",")})`).join(",")}), LEAVES[TWIGS]=vec4[](${TWIGS.map((t) => `vec4(${t.slice(4).map(f).join(",")})`).join(",")});
// How far a place is from a box, or from its shade when the thing itself lies so much lower than the top of the body.
float beside(vec2 p, vec4 box, vec2 slant, float lower) {
  slant*=lower; p-=box.xy; p-=clamp(p,min(slant,0.),max(slant,0.));
  return length(max(abs(p)-box.zw,0.));
}
const vec4 READ=vec4(${READ.map(f).join(",")}), KEYPAD=vec4(${KEYPAD.map(f).join(",")});
vec3 tree(vec2 q, vec3 l) {
  // Over the day the sun looks through other parts of the tree: day goes round with it, and the twigs, their leaves and how near they are with that.
  // A low sun draws everything out, away from itself.
  vec2 far=normalize(l.xy); vec3 left=vec3(1); float day=atan(l.x,l.y)*2.6, low=max(l.z,.42)-1.; vec2 at=q; q+=far*dot(q,far)*low;
  vec2 slant=l.xy/l.z; float clear=smoothstep(2.,14.,beside(at,READ,slant,${f(DEPTH.top)}))*mix(.3,1.,smoothstep(0.,12.,beside(at,KEYPAD,slant,${f(-DEPTH.key)})));
  for (int k=0;k<TWIGS;k++) {
    vec4 e=TWIG[k], w=LEAVES[k]; float own=float(k)*2.4;
    e+=vec4(12.*sin(day+own),20.*sin(day*.9+own*2.),13.*sin(day*1.1+own*3.),15.*sin(day*.8+own)); w.x*=cos(day*.7+own*.5); w.z*=.56*(1.+.35*sin(day*.9+own*4.));
    e.xy+=far*dot(e.xy,far)*low; e.zw+=far*dot(e.zw,far)*low;
    float size=length(e.zw-e.xy), pace=size/w.w; vec2 u=(e.zw-e.xy)/size, d=q-e.xy;
    vec2 m=vec2(dot(d,u),dot(d,vec2(-u.y,u.x))); float t=m.x/size, reach=w.y*1.25;
    if (m.x<-w.z*2.||m.x>size+reach+w.z*2.||abs(m.y-w.x*t*t)>reach+w.z*2.) continue;
    float bow=w.x+.05*size*sin(wind.x+own); m.y-=bow*t*t;
    float dark=(ramp(m.y+.6,w.z)-ramp(m.y-.6,w.z))*ramp(m.x,w.z)*ramp(size-m.x,w.z)*clear;
    int first=int(floor((m.x-reach)/pace));
    for (int i=max(first,0);i<=min(first+8,int(w.w));i++) {
      // No leaf is like the next: another length, another angle, nearer to the window or further from it, and here and there one is missing.
      vec4 h=fract(sin(float(i*7+k*31+5)*vec4(12.99,78.23,37.72,53.12))*43758.5), g=.5+.5*sin(day*(.7+.6*h.yzwx)+h*6.3);
      float side=i==int(w.w)?.1:h.x<.5==((i&1)==0)||h.y<.6?(i&1)==0?1.:-1.:.5, foot=(float(i)+.8*(h.w-.5))*pace, soft=w.z*(.55+1.1*g.w);
      float a=side*(.2+.75*g.x)+2.*bow*foot/(size*size)+.08*sin(wind.y+own+h.y*6.3);
      vec2 o=vec2(m.x-foot,m.y+bow*(t*t-foot*foot/(size*size))), c=vec2(cos(a),sin(a)); o=vec2(dot(o,c),dot(o,vec2(-c.y,c.x)));
      // Half its width along the leaf, widest before the middle. Then blurred along and across, the way the round sun does it.
      // One that would hang over the display or the tape is as much smaller as it takes to stay beside them. Over the keys hang only leaves so far
      // away that the sun shows past them: their shade is light and soft.
      float len=w.y*(.4+.8*g.z)*smoothstep(.08,.2,h.z), near=99., keys=99.; vec2 root=e.xy+u*foot+vec2(-u.y,u.x)*bow*foot*foot/(size*size), along=(u*c.x+vec2(-u.y,u.x)*c.y)*len;
      for (int n=0;n<4;n++) { vec2 b=root+along*float(n)/3.; b-=far*dot(b,far)*low/(1.+low); near=min(near,beside(b,READ,slant,${f(DEPTH.top)})); keys=min(keys,beside(b,KEYPAD,slant,${f(-DEPTH.key)})); }
      len*=smoothstep(soft*.6+1.,soft*.6+7.,near); keys=smoothstep(soft*.5,soft*.5+8.,keys); soft*=mix(1.5,1.,keys);
      float x=clamp(o.x/max(len,.1),.06,1.), half_=len*(.09+.06*h.w+.005*w.z)*3.*sqrt(x)*(1.-x)*(1.-x*.3), y=o.y-(.1+.3*(h.x-.2))*len*x*(1.-x)*side;
      // A shade no longer than its blur would be a stain, not a leaf: it is left out.
      dark=1.-(1.-dark)*(1.-(ramp(y+half_,soft)-ramp(y-half_,soft))*ramp(o.x-.02*len,soft)*mix(.3,1.,keys)*smoothstep(3.,5.,len/soft));
    }
    left*=1.-(1.-LEAF)*dark;
  }
  // Leaves far behind them: only their gaps are seen, each as a round picture of the sun, one over the other.
  vec2 a=(at-vec2(-150,30.+14.*sin(day)))/vec2(60,62), b=(at-vec2(150,-70))/vec2(66,46), c=(at-vec2(120,92))/vec2(68,36), d=(at-vec2(-70.+40.*sin(day*.8),-108))/vec2(50,26);
  float thick=min(1.,1.1*((.8-.35*sin(day*.7))*exp(-dot(a,a))+(.8+.3*sin(day*.7))*exp(-dot(b,b))+.9*exp(-dot(c,c))+.8*exp(-dot(d,d))))*clear, dark=1.;
  if (thick>.02) {
    q+=11.*vec2(day,-day*.6);
    vec2 g=floor(q/12.);
    for (int j=0;j<9;j++) {
      vec2 c=g+vec2(j%3-1,j/3-1); vec4 h=fract(sin(dot(c,vec2(127.1,311.7))*vec4(1,1.7,2.3,3.1))*43758.5);
      vec2 o=q-(c+.5+.9*(h.xy-.5))*12.-1.5*vec2(sin(wind.x+h.z*6.3),sin(wind.z+h.w*6.3));
      dark*=1.-h.z*h.z*.95*(1.-smoothstep(5.2,10.2,length(o)));
    }
    left*=mix(vec3(1),1.-(1.-LEAF)*dark,thick);
  }
  return left;
}`;

/** The sun is so far away that its light is the same all along a beam: what is left of it at the height of the body's top is all there is to know. */
export const SHADE = /* glsl */ `#version 300 es
precision highp float; precision highp int;
${WINDOW}
${TREE}
out vec4 color;
void main() {
  vec2 q=view.xy+(gl_FragCoord.xy/${f(SHADE_SIDE)}-.5)*size*view.z*${f(SHADE_ROOM)}; vec3 l=normalize(lamp);
  // The window is drawn nearer than it stands, so its bars are blurred by more than the size of the sun.
  color=vec4(mix(vec3(1),panes(vec3(q,${f(DEPTH.top)}),l,lampSize.y*2.2)*tree(q,l),through),1);
}`;
