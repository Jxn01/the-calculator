// From the kept light to the screen: where a pixel has few samples yet its neighbours on the same surface help out, less with every sample.
import { RAYS } from "./shade.ts";
import { FILM } from "./tone.ts";

/** With so many samples a pixel needs no help. */
export const ALONE = 64;

export const SHOW = /* glsl */ `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
uniform sampler2D past, known, spread, breeze, early; uniform float fade;  // early: the first picture, and how much of this one covers it
uniform vec2 size, inner; uniform vec3 exposure; uniform bool sways;
uniform vec4 brow;  // the colour of the page above the picture, and over how many pixels the desk takes it
out vec4 color;
${FILM}
float bright(vec3 c) { return dot(c,vec3(.25,.65,.1)); }
vec3 helped(ivec2 at) {
  vec4 c=texelFetch(past,at,0), k=texelFetch(known,at,0); int id=int(k.z*255.+.5);
  if (c.a>=${ALONE}.||id==6||id==0) return c.rgb;
  float l=bright(c.rgb), all=max(c.a,.5), few=1./all; vec3 sum=c.rgb*all; int wide=c.a<6.?2:1;
  ivec2 end=ivec2(inner)-1;
  // How much the pixels around differ, on the same surface: a wide spread is a noisy place, and a pixel may be further off there.
  float one=l, two=l*l, n=1.;
  for (int i=0;i<9;i++) {
    if (i==4) continue;
    ivec2 b=clamp(at+ivec2(i%3-1,i/3-1)*wide,ivec2(0),end); vec4 m=texelFetch(known,b,0); vec2 turn=(m.xy-k.xy)*2.;
    if (int(m.z*255.+.5)!=id||dot(turn,turn)>.05) continue;
    if (abs(m.w-k.w)>.12) return c.rgb;  // print: nothing is sharper than its edge
    float h=bright(texelFetch(past,b,0).rgb); one+=h; two+=h*h; n++;
  }
  one/=n; float spread_=max(two/n-one*one,0.)/(one*one+1e-4), to=mix(one,l,1./n);
  for (int y=-2;y<=2;y++) for (int x=-2;x<=2;x++) {
    if (x==0&&y==0||c.a>24.&&max(abs(x),abs(y))>1) continue;
    ivec2 b=clamp(at+ivec2(x,y)*wide,ivec2(0),end); vec4 m=texelFetch(known,b,0);
    if (int(m.z*255.+.5)!=id) continue;
    vec4 h=texelFetch(past,b,0); vec2 turn=(m.xy-k.xy)*2.; float other=1./max(h.a,.5);
    // The middle of the neighbours says more about this place than one pixel that has few samples.
    float off=(bright(h.rgb)-to)/(.01+one), w=min(h.a,${ALONE}.)*exp(-float(x*x+y*y)*.22-dot(turn,turn)*60.-abs(m.w-k.w)*40.-off*off/(2.*min(spread_,1.5*(few+other))+.002));
    sum+=h.rgb*w; all+=w;
  }
  return mix(sum/all,c.rgb,smoothstep(${ALONE / 2}.,${ALONE}.,c.a));
}
void main() {
  vec3 c=vec3(0);
  // At another size between the four pixels around. The filter is asked for in one place, for a card's compiler writes it out anew for each.
  bool same=inner==size; vec2 p=gl_FragCoord.xy/size*inner-.5, g=floor(p), u=p-g; u=u*u*(3.-2.*u);
  for (int i=0;i<(same?1:4);i++) {
    ivec2 to=ivec2(i&1,i>>1); vec2 w=mix(1.-u,u,vec2(to));
    c+=helped(same ? ivec2(gl_FragCoord.xy) : clamp(ivec2(g)+to,ivec2(0),ivec2(inner)-1))*(same?1.:w.x*w.y);
  }
  // A camera sharpens what its lens left soft, and overdoes it a little: beside a strong edge the bright side is brighter and the dark one darker.
  ivec2 at=ivec2(p+.5), end=ivec2(inner)-1; int far=int(inner.y/1400.+1.3); float here=bright(c), beside=0.;
  for (int i=0;i<4;i++) beside+=.25*bright(texelFetch(past,clamp(at+ivec2(i%2*2-1,i/2*2-1)*far,ivec2(0),end),0).rgb);
  c*=1.+camera*.3*clamp((here-beside)/(here+beside+.02),-.35,.35)*smoothstep(8.,${ALONE}.,texelFetch(past,at,0).a);
  if (sways) c*=textureLod(breeze,gl_FragCoord.xy/size,0.).rgb;
  c=film(c,gl_FragCoord.xy);
  // At the top the desk ends in the colour that the page has there. Paper does not: it goes on under the edge.
  if (brow.a>0.&&int(texelFetch(known,ivec2(gl_FragCoord.xy/size*inner),0).z*255.+.5)!=2) c=mix(brow.rgb,c,smoothstep(0.,brow.a,size.y-gl_FragCoord.y-.5));
  if (fade<1.) c=mix(texelFetch(early,ivec2(gl_FragCoord.xy),0).rgb,c,fade);
  color=vec4(c,1);
}`;

/** The leaves' part of the picture is so many times smaller each way: their shade is soft. */
export const COARSE = 3;
// While the leaves move. The kept light is always that of still air; how much brighter or darker the moved leaves make a place is worked out for this
// one frame, without chance, and never kept. So nothing can add up, and the picture ends exactly where it was.
export const SWAY = /* glsl */ `${RAYS}
uniform vec3 wind;  // see the tree
uniform sampler2D past, swayed;  // swayed: the shade as it is now; shade is that of still air
out vec4 color;
void main() {
  color=vec4(1); vec2 at=gl_FragCoord.xy*${COARSE}.; vec3 d=normalize(vec3(view.xy+along(at-size*.5)*view.z,TOP)-eye)+vec3(1e-6,1.3e-6,0), c=max(textureLod(past,at/size,0.).rgb,1e-4);
  Hit hit; Surface s; bool glass; vec3 p, l, still, now, sheen, start=eye, to=d; int on=NOTHING, key=-1;
  // What the eye meets, and then whether the sun reaches it.
  for (int i=0;i<2;i++) {
    Hit h=meet(start,to,on,key);
    if (i==0) {
      if (h.what==NOTHING) return;
      hit=h; glass=hit.what==ON_GLASS||hit.what==ON_CELLS; p=eye+d*hit.t; l=toLamp(p,vec2(0)); still=lampLight(p,l); now=beam(swayed,p,l,lamp,shine,cone,through)-still;
      if (glass) s=Surface(vec3(0,0,1),vec3(0,0,1),vec3(1),vec3(0),0.,.04); else s=look(hit,p);
      // The tree in every gloss, whether the sun reaches it or not.
      float a=s.rough*s.rough*1.15, fr=s.gloss+(1.-s.gloss)*glancing(dot(s.n,-d))*(1.-s.rough)*(1.-s.rough); vec3 m=reflect(d,s.n); sheen=sky*fr*(roof(p,m,a,wind)-roof(p,m,a));
      if (hit.what==ON_GLASS) sheen*=glare.z*(1.-.8*caseAt(p.xy).third);
      if (now==vec3(0)||dot(s.g,l)<=0.) break;
      start=p+s.g*.006; to=l; on=hit.what; key=hit.key;
    } else if (h.what==NOTHING) {
      if (!glass) sheen+=now*answers(s,-d,l,lampSize.y);
      else { vec4 k=mirrored(p,d,s.n,hit.what==ON_GLASS); sheen+=max(c-k.rgb*k.a,0.)*now*l.z/(still*l.z+windowLight(p,s.n)+room); }
    }
  }
  color.rgb=clamp((c+sheen)/c,.2,4.);
}`;
