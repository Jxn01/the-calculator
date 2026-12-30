// What is kept from one picture to the next. Every pixel carries how many samples its light is worth. A change makes that number smaller by as much
// as it may have changed the light there, and the new samples are added to what is left.
//
// How much a kept value is worth: with n samples its error is s²/n, where s² is the noise of one sample. If the light may have changed by d since, the
// error is s²/n + d², which is the error of n / (1 + n d²/s²) samples. Nothing else decides here: q below is d²/s², added up over everything that moved.
import { MM, SHEET, along, frame, laid } from "./layout.ts";
import { TAPE_PIECES, f } from "./measures.ts";
import { RAYS } from "./shade.ts";

/** How high somebody's eye is above the desk, how far it stands towards the reader, and how far it goes to each side: less than two degrees. */
const EYE = 450, STAND = 96, LEAN = 14.5;

export interface Camera {
  /** Pixels of the picture. */ width: number; height: number;
  /** The middle of the picture at the height of the body's top, and millimetres in a pixel. */ view: [number, number, number];
  eye: [number, number, number];
  /** Where the eye rests. */ rest: [number, number];
}

/** The camera for a window in CSS pixels, a picture of so many pixels, and a lean from −1 to 1. The top of the body stays where it is whatever the lean. */
export function camera(size: { width: number; height: number; bottom: number }, width: number, height: number, lean: readonly [number, number]): Camera {
  const at = frame(size.width, size.height, size.bottom), pixel = MM / at.unit;
  const x = (size.width / 2 - at.left - SHEET.width / 2 * at.unit) * pixel, y = -(size.height / 2 - at.top - SHEET.height / 2 * at.unit) * pixel;
  const rest = along(x, y * 0.6 - STAND);
  return { width, height, view: [...along(x, y), pixel * size.height / height], eye: [...along(x + lean[0] * LEAN, y * 0.6 - STAND + lean[1] * LEAN), EYE], rest };
}

/** Where a point of the calculator is in the picture, in pixels from the lower left corner. The shader does the same. */
export function pixelOf(c: Camera, [x, y, z]: readonly [number, number, number], top: number): [number, number] {
  const k = (c.eye[2] - top) / (c.eye[2] - z);
  const [right, up] = laid(c.eye[0] + (x - c.eye[0]) * k - c.view[0], c.eye[1] + (y - c.eye[1]) * k - c.view[1]);
  return [right / c.view[2] + c.width / 2, up / c.view[2] + c.height / 2];
}

/** Keys that move at one moment and are looked at one by one. */
export const MOVERS = 8;

/** Samples are only added up here; what they are worth is decided once a picture. */
export const SAMPLE = /* glsl */ `${RAYS}
uniform sampler2D past; uniform float enough;  // pixels that have as many need no more
out vec4 color;
void main() {
  if (texelFetch(past,ivec2(gl_FragCoord.xy),0).a>=enough) discard;
  color=vec4(seen(),1);
}`;

export const MERGE = /* glsl */ `${RAYS}
uniform sampler2D past, known, fresh;  // the light so far, the surface it belongs to, and the sum of the new samples
// eyeKept: from where the kept light is seen; eyeWas: where the eye was one frame ago.
uniform vec2 sizeWas; uniform vec3 viewWas, eyeWas, eyeKept, press[20], pressWas[20]; uniform float bendWas[${TAPE_PIECES + 2}], blurred[20];  // blurred: how far a key went while the last picture was taken
uniform int movers, moverKey[${MOVERS}], fading; uniform vec4 moverAt[${MOVERS}]; uniform vec2 moverHigh[${MOVERS}];
// The light as it was one frame ago, and whether it was another.
uniform bool relit; uniform sampler2D shadeWas; uniform vec3 lampWas, shineWas, wallWas, sillWas, skyWas, roomWas, deskWas; uniform vec2 lampSizeWas, halfWas; uniform float coneWas, throughWas;
uniform float glareMoved, most;  // most: no pixel is worth more samples than that
uniform vec4 moved;    // the light's change, how far the paper came out, how much it rose or fell, the change of the ink
layout(location=0) out vec4 color; layout(location=1) out vec4 surface;

// One sample is wrong by about a fifth of the light.
const float NOISE=.2, MOST_NOISE=.1;
// What a guess is worth, in samples.
const float GUESS=4.;
float doubt(float d) { d/=NOISE; return d*d; }

vec2 onTop(vec3 p, vec3 from) { return from.xy+(p.xy-from.xy)*((from.z-TOP)/(from.z-p.z)); }
// How high the paper was at y.
float paperWas(float y) {
  float u=(y-BODY.y)/PIECE+1.; int i=clamp(int(floor(u)),0,${TAPE_PIECES - 1}); u-=float(i);
  float a=bendWas[i], b=bendWas[i+1], c=bendWas[i+2];
  return .5*((a-2.*b+c)*u*u+2.*(b-a)*u+a+b);
}
float paperIs(float y) { float y0, size; vec3 k=pieceOf(pieceAt(y),y0,size); float u=(y-y0)/size; return (k.x*u+k.y)*u+k.z; }
// Whether the way from p to the light goes through a box, with a margin that grows with the distance as a half shadow does.
bool crosses(vec3 p, vec3 l, vec2 middle, vec2 half_, vec2 high) {
  if (high.y<=p.z) return false;
  vec2 t=max((high-p.z)/l.z,0.); float m=.15+view.z+t.y*lampSize.y*3.;
  vec2 a=(middle-half_-m-p.xy)/l.xy, b=(middle+half_+m-p.xy)/l.xy, lo=min(a,b), hi=max(a,b);
  return max(max(lo.x,lo.y),t.x)<min(min(hi.x,hi.y),t.y);
}

// A number a half float can hold, above or below by chance, so that thousands of small steps go nowhere on the whole.
vec3 kept(vec3 c, vec3 by) { c=max(c,1e-6); vec3 e=exp2(floor(log2(c))-10.); return floor(c/e+by)*e; }

// The sun is a formula but for what stands in its way, and four rays to its rim tell that. So when it moves, the old sun is taken out of the kept
// light and the new one put in, without chance. Every step takes out what the last one put in: nothing adds up, however many there are.
// Where only some of the rays arrive that is no more than a guess. Gives how doubtful it is, in samples.
float suns(Surface s, vec3 p, vec3 back, int what, int own, out vec3 now, out vec3 then) {
  vec3 o=p+s.g*.006; int open=0, opened=0; bool moves=lamp!=lampWas;
  now=then=vec3(0);
  // The same parts of the sun every time.
  float turn=texelFetch(spread,ivec2(gl_FragCoord.xy)&63,0).b;
  // First to the sun as it is, then to the sun as it was.
  for (int i=0;i<(moves?8:4);i++) {
    bool past_=i>3; vec3 l=toDisc(o,vec2((float(i&3)+turn)*.25,.95),past_?lampWas:lamp,past_?lampSizeWas.x:lampSize.x);
    if (dot(s.g,l)<=0.||meet(o,l,what,own).what!=NOTHING) continue;
    if (!past_) { open++; now+=beam(shade,o,l,lamp,shine,cone,through)*answers(s,back,l,lampSize.y); }
    if (past_||!moves) { opened++; then+=beam(shadeWas,o,l,lampWas,shineWas,coneWas,throughWas)*answers(s,back,l,lampSizeWas.y); }
  }
  now*=.25; then*=.25;
  return moves&&(open!=opened||open%4!=0) ? 1. : 0.;
}

void main() {
  ivec2 here=ivec2(gl_FragCoord.xy);
  vec3 d=normalize(vec3(view.xy+along(gl_FragCoord.xy-size*.5)*view.z,TOP)-eye)+vec3(1e-6,1.3e-6,0);
  Hit hit=meet(eye,d,NOTHING,-1);
  vec3 p=eye+d*hit.t, was=p, l=normalize(lamp-p), n=vec3(0,0,1), shift=vec3(0), glass=vec3(0); bool bent=false;  // glass: its slope, for it is faintly domed; 0 where there is none; bent: at its rim
  vec3 mirror[3]=vec3[](vec3(0),vec3(0),vec3(0));  // what the glass mirrors: now, as seen from where the eye was, and in the light as it was
  Surface s;
  float q=doubt(moved.x), slot=0., shade=0.; bool stays=viewWas==view&&eyeKept==eye&&sizeWas==size; int id=hit.what==ON_KEY?8+hit.key:hit.what;

  if (hit.what==ON_GLASS||hit.what==ON_CELLS) {
    bool display=hit.what==ON_GLASS; vec4 c=display?DISPLAY:SOLAR; float r=RIM[display?0:1], e=-slab(p.xy-c.xy,c.zw,r);
    vec2 b=p.xy-under(-d,GLASS-REFLECTOR);
    if (display&&slab(b-LCD.xy,LCD.zw,${f(2 * MM)})<0.) {
      // The reflector shows through the glass as if it were less deep.
      was.xy+=d.xy/-d.z*(GLASS-REFLECTOR)/DENSE; was.z-=(GLASS-REFLECTOR)/DENSE;
      q+=doubt(.2*glareMoved);
      if (fading>0) {
        vec2 s=p.xy-under(-d,GLASS-SEGMENTS), g=b+under(l,gapAt(b)); float o=view.z*.7;
        // The digit itself and its shadow, each at this place and at four around it, and the foil that shines between them.
        float most_=0.;
        for (int i=0;i<14;i++) {
          int k=i%3, j=i/3; vec2 v=j<4?vec2(j&1,j>>1)*2.-1.:vec2(0), ink=crystal(k==0?s+v*o:k==1?g+v*max(o,.17):b+v*.28);
          most_=max(most_,(k==0?1.:k==1?j<4?.5:.6:.3)*(ink.y+(j<4?0.:moved.w*ink.x)));
        }
        q+=doubt(most_);
      }
    } else { id=0; q+=doubt(10.*distance(eye,eyeWas)/eye.z); }
    if (e>.07) glass=glassSlope(p.xy-c.xy,c,r,e);
    bent=e<.27+view.z;
    if (e>.07) for (int i=eye!=eyeWas||relit?0:3;i<3;i++) {
      bool past_=i==2; if (i==1&&eye==eyeWas||past_&&!relit) continue;
      vec4 m=mirrored(p,i==1?normalize(p-eyeWas):d,glass,display,past_?wallWas:wall,past_?sillWas:sill,past_?halfWas:halfWindow,past_?skyWas:sky,past_?roomWas:room,past_?deskWas:desk,past_&&through>0.?throughWas/through:1.);
      mirror[i]=m.rgb*m.a;
    }
    // What the glass mirrors slides over it: the old goes, the new comes, both without chance.
    if (eye!=eyeWas) shift=mirror[0]-mirror[1];
  } else {
    s=look(hit,p); n=s.g; shade=sqrt(dot(s.col,vec3(.25,.65,.1)));
    if (hit.what==ON_KEY) {
      vec3 a=press[hit.key], z=pressWas[hit.key];
      float up=(a.x-z.x)*TRAVEL-dot(p.xy-capOf(hit.key).at,z.yz-a.yz);
      was.z+=up; q+=doubt(.3*(abs(up)+blurred[hit.key])); if (up!=0.) stays=false;
    } else if (hit.what==ON_PAPER) {
      was.y-=moved.y; if (was.y>BODY.y-LIP) was.z+=paperWas(was.y)-paperIs(p.y); q+=doubt(.02*moved.y+.2*moved.z); if (moved.y+moved.z>0.) stays=false;
      if (p.y<BODY.y-LIP+.4+2.*moved.y) slot=2.*min(1.,moved.y*10.);  // out of the dark of the slot into the light
    }
    if (moved.y+moved.z>0.&&hit.what!=ON_PAPER&&tapeEnd>0.) {
      vec2 e=vec2(max(abs(p.x)-PAPER,0.),max(p.y-BODY.y-tapeEnd,max(BODY.y-INSIDE-p.y,0.)));
      float near=doubt((.2*moved.y+.1*moved.z)/(1.+dot(e,e)*.05)); if (hit.what==IN_WELL) slot=near; else q+=near;
      if (p.y>BODY.y-9.&&crosses(p,l,vec2(0,BODY.y+tapeEnd*.5),vec2(PAPER,tapeEnd*.5),vec2(0,tapeTop))) q+=doubt(.25*moved.y+.3*moved.z);
    }
  }
  q+=doubt(1.5*distance(eye,eyeWas)/eye.z);
  float other=q;  // what does not come from the shadows of keys or the dark of the slot
  q+=slot;
  for (int i=0;i<movers;i++) {
    if (hit.what==ON_KEY&&hit.key==moverKey[i]) continue;
    vec4 m=moverAt[i]; vec2 e=max(abs(p.xy-m.xy)-m.zw,0.); float r=dot(e,e), h=moverHigh[i].y-moverHigh[i].x;
    q+=doubt(min(.15,.08*h*(m.z+m.w)/(PI*(r+h*h+.5)))*exp(-r*.01));
    if (crosses(p,l,m.xy,m.zw,moverHigh[i])) q+=2.;
  }

  // The past of this point, where it was.
  vec4 old=vec4(0); // The way back is the difference of two like sums, or their rounding would push the picture a little further every time.
  vec2 there=((laid(onTop(was,eyeKept)-onTop(p,eye)+view.xy-viewWas.xy)+gl_FragCoord.xy*view.z)-size*.5*view.z)/viewWas.z+sizeWas*.5;
  if (stays||sizeWas==size&&distance(there,gl_FragCoord.xy)<.02) {
    old=texelFetch(past,here,0);
    if (int(texelFetch(known,here,0).z*255.+.5)!=id) { old.a=min(old.a,GUESS); q+=.1; }
  }
  else if (sizeWas.x>1.&&min(there.x,there.y)>.5&&all(lessThan(there,sizeWas-.5))) {
    vec2 g=floor(there-.5), u=there-.5-g; float all_=0.;
    vec4 t[4]; vec4 w=vec4((1.-u.x)*(1.-u.y),u.x*(1.-u.y),(1.-u.x)*u.y,u.x*u.y);
    for (int i=0;i<4;i++) {
      ivec2 at=ivec2(g)+ivec2(i&1,i>>1); vec4 k=texelFetch(known,at,0);
      w[i]*=int(k.z*255.+.5)==id&&dot(k.xy*2.-1.,n.xy)>dot(n.xy,n.xy)-.35?1.:0.; t[i]=texelFetch(past,at,0); all_+=w[i];
    }
    if (all_>.999) {
      // All four belong to this surface: a curve through sixteen keeps it sharp, however often it is moved.
      vec2 a=u*(-.5+u*(1.-.5*u)), b=1.+u*u*(-2.5+1.5*u), c=u*(.5+u*(2.-1.5*u)), e=u*u*(-.5+.5*u), m=b+c, x=(g+.5+c/m)/sizeWas, y=(g-.5)/sizeWas, z=(g+2.5)/sizeWas;
      vec3 sharp=textureLod(past,vec2(x.x,y.y),0.).rgb*m.x*a.y+textureLod(past,vec2(y.x,x.y),0.).rgb*a.x*m.y+textureLod(past,x,0.).rgb*m.x*m.y
        +textureLod(past,vec2(z.x,x.y),0.).rgb*e.x*m.y+textureLod(past,vec2(x.x,z.y),0.).rgb*m.x*e.y;
      sharp/=m.x*a.y+a.x*m.y+m.x*m.y+e.x*m.y+m.x*e.y;
      vec3 low=min(min(t[0],t[1]),min(t[2],t[3])).rgb, high=max(max(t[0],t[1]),max(t[2],t[3])).rgb;
      old=vec4(clamp(sharp,low*.9,high*1.1),dot(w,vec4(t[0].a,t[1].a,t[2].a,t[3].a)));
    } else if (all_>.02) old=(t[0]*w.x+t[1]*w.y+t[2]*w.z+t[3]*w.w)/all_;
    // This surface was hidden, or it only just reaches the middle of the pixel. What was here is a guess, for the neighbours to correct.
    if (all_<.3) { vec4 k=texelFetch(past,clamp(ivec2(there),ivec2(0),ivec2(sizeWas)-1),0); old=vec4(mix(k.rgb,old.rgb,all_/.3),min(k.a,GUESS)); q+=.1; }
    // Between two pixels the past is a little less sure.
    q+=.004*(1.-abs(1.-2.*u.x)*abs(1.-2.*u.y));
    if (sizeWas!=size) old.a=min(old.a,6.);
  }
  old.rgb=max(old.rgb+shift,0.);
  if (relit&&hit.what!=NOTHING) {
    bool behind=hit.what==ON_GLASS||hit.what==ON_CELLS; if (behind) s=Surface(n,n,vec3(1),vec3(0),1.,0.);
    // The window and the room change slowly over a surface, and what is hidden of them stays hidden.
    float up=.5+.5*s.n.z; vec3 now, then, wide=windowLight(p,s.n)+room*up+desk*(1.-up), was_=wideLight(p,s.n,wallWas,sillWas,halfWas,skyWas)+roomWas*up+deskWas*(1.-up);
    q+=suns(s,p,-d,hit.what,hit.key,now,then);
    if (behind) {
      // Under the glass all light takes the same way, so it is enough to know how much more or less there is.
      // What the glass mirrors is not under it: the window as it stood goes, the window as it stands comes.
      if (bent) { q+=1.; other+=1.; }  // its bent rim is thinner than a pixel, and what glints there is far brighter than the rest
      old.rgb=max(old.rgb-mirror[2],0.)*(now+wide)/(then+was_)+mirror[0];
      q+=doubt(1.5*moved.x);
    } else {
      // In half shade more may be taken out than there was, and right on an edge there is no slope to count with: then the past is a guess.
      vec3 to=(old.rgb-then)*wide/was_+now;
      // The change is worked out for the middle of the pixel. Where it is large, as on the glossy edge of a key, the rest of the pixel may differ.
      float off=doubt(.3*dot(abs(now-then),vec3(.25,.65,.1))/(dot(old.rgb,vec3(.25,.65,.1))+.01)); if (off==off) { q+=off; other+=off; }
      if (!all(greaterThanEqual(to,old.rgb*.05))) { q+=1.; to=to==to?max(to,old.rgb*.05):old.rgb; }
      old.rgb=to;
    }
  }

  // What is no number would stay for good and spread to its neighbours: then the past is forgotten.
  if (!all(lessThan(old.rgb+mirror[0]+mirror[1]+mirror[2],vec3(1e4)))) old=vec4(0);
  vec4 sum=texelFetch(fresh,here,0);
  if (q>.0005&&sum.a>.5&&old.a>0.) {
    // Where the light has changed, what is kept may not be further off than the neighbours' new light allows.
    vec3 a=vec3(0), b=vec3(0); float k=0.;
    for (int y=-1;y<2;y++) for (int x=-1;x<2;x++) { vec4 t=texelFetch(fresh,here+ivec2(x,y),0); if (t.a>0.) { t.rgb/=t.a; a+=t.rgb; b+=t.rgb*t.rgb; k++; } }
    a/=k; b=max(b/k-a*a,0.);
    // Edges, half shadows and the dark between the keys are far noisier than the rest: there the past is worth more against the same doubt.
    float noise=dot(b,vec3(.25,.65,.1))*sum.a/(dot(a*a,vec3(.25,.65,.1))+1e-5);
    q=other+(q-other)*clamp(NOISE*NOISE/noise,MOST_NOISE,1.);
    b=sqrt(b); vec3 to=clamp(old.rgb,a-2.*b-.01,a+2.*b+.01);
    old.rgb=mix(old.rgb,to,min(1.,q*4.));
  }
  float worth=min(old.a/(1.+old.a*q),most), whole=worth+sum.a;
  vec3 c=whole>0.?(old.rgb*worth+sum.rgb)/whole:vec3(0);
  color=vec4(kept(c,texelFetch(spread,(here+ivec2(chance[0]*64.))&63,0).rgb),whole);
  surface=vec4(n.xy*.5+.5,float(id)/255.,shade);
}`;
