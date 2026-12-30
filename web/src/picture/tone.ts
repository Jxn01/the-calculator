// From light to the screen: bright things bend towards white like on film, and keep their hue on the way there.
import { f } from "./measures.ts";
import { SPREAD } from "./noise.ts";

/** What is brighter than this bends; how far beyond it nothing but white is left, in parts of what is above the knee; how fast bright colours grow pale. */
const KNEE = 0.74, FULL = 1.5, PALE = 0.15;
/** Linear light to cone responses and on to lightness and two opponent colours (Oklab), row by row. */
const CONES = [0.4122214708, 0.5363325363, 0.0514459929, 0.2119034982, 0.6806995451, 0.1073969566, 0.0883024619, 0.2817188376, 0.6299787005];
const OPPONENT = [0.2104542553, 0.793617785, -0.0040720468, 1.9779984951, -2.428592205, 0.4505937099, 0.0259040371, 0.7827717662, -0.808675766];
const FROM_OPPONENT = [1, 0.3963377774, 0.2158037573, 1, -0.1055613458, -0.0638541728, 1, -0.0894841775, -1.291485548];
const FROM_CONES = [4.0767416621, -3.3077115913, 0.2309699292, -1.2684380046, 2.6097574011, -0.3413193965, -0.0041960863, -0.7034186147, 1.707614701];

type Three = [number, number, number];
const by = (m: readonly number[], v: Three): Three => [0, 3, 6].map((i) => m[i]! * v[0] + m[i + 1]! * v[1] + m[i + 2]! * v[2]) as Three;
export const oklab = (c: Three): Three => by(OPPONENT, by(CONES, c).map(Math.cbrt) as Three);

/** The same curve as the shader's, for tests. */
export function tone(c: Three): Three {
  const top = Math.max(...c), d = 1 - KNEE, u = (top - KNEE) / d;
  if (top <= KNEE) return c;
  const now = KNEE + d * (u < FULL ? u * (1 + u / (FULL * FULL)) / (1 + u) : 1), pale = 1 / (PALE * (top - now) + 1);
  const [l, a, b] = oklab(c.map((v) => now + (v * now / top - now) * pale) as Three), [, a0, b0] = oklab(c);
  const k = Math.hypot(a, b) / Math.max(Math.hypot(a0, b0), 1e-5);
  return by(FROM_CONES, by(FROM_OPPONENT, [l, a0 * k, b0 * k]).map((v) => v ** 3) as Three);
}

/** A shader counts its matrices column by column: the same numbers in the same order are the transposed matrix, so it stands on the right. */
const mat = (m: readonly number[]): string => `mat3(${m.map(f).join(",")})`;
export const TONE = /* glsl */ `
vec3 oklab(vec3 c) { return pow(max(c*${mat(CONES)},0.),vec3(1./3.))*${mat(OPPONENT)}; }
vec3 tone(vec3 c) {
  const float knee=${f(KNEE)}, d=1.-knee; float top=max(c.r,max(c.g,c.b));
  if (top<=knee) return c;
  float u=min((top-knee)/d,${f(FULL)}), now=knee+d*u*(1.+u*${f(1 / FULL ** 2)})/(1.+u), pale=1./(${f(PALE)}*(top-now)+1.);
  vec3 q=oklab(now+(c*now/top-now)*pale), was=oklab(c);
  q=vec3(q.x,was.yz*length(q.yz)/max(length(was.yz),1e-5))*${mat(FROM_OPPONENT)};
  return q*q*q*${mat(FROM_CONES)};
}`;

/** From linear light to the values of a screen, from 0 to 1. */
export const screen = (c: Three): Three => tone(c).map((v) => v <= 0.0031308 ? v * 12.92 : 1.055 * v ** (1 / 2.4) - 0.055) as Three;

/** How much less light the corner of a picture gets than its middle, by the distance from there in parts of the longer side. The shader does the same. */
const SLANT = 0.33;
export const slanted = (u: number): number => (1 + SLANT * u * u) ** -2;

/** What a lens scatters of all the light in front of it: with it no black is quite black, and it is a little violet. */
export const VEIL: Three = [0.0026, 0.0021, 0.0037];

/**
 * Everything that happens to the light of a finished pixel on its way to the screen. Needs the uniforms spread, size, exposure and camera: how much of
 * what a real camera adds is seen, from 0 to 1.
 */
export const FILM = /* glsl */ `
${TONE}
float speck(vec2 p) { vec2 g=floor(p), u=p-g; u=u*u*(3.-2.*u); vec4 h=fract(sin(vec4(0,1,57,58)+dot(mod(g,1024.),vec2(1,57)))*43758.5); return mix(mix(h.x,h.y,u.x),mix(h.z,h.w,u.x),u.y)-.5; }
uniform float camera;
vec3 film(vec3 light, vec2 pixel) {
  // A lens gives its corners less: the light goes through it at a slant and the opening looks narrower from there.
  vec2 u=(pixel-.5*size)/max(size.x,size.y); float k=1.+${f(SLANT)}*dot(u,u);
  vec3 c=max(light*exposure/(k*k)+camera*vec3(${VEIL.map(f).join(",")}),0.);
  // Light comes in single grains, so a sensor counts it with an error that grows with the root of it. Its colours are counted in different places, and
  // where it is dark a camera smooths them, so that they stay as soft spots of red, green and blue.
  // A photograph has about as many dots whatever screen shows it: on a fine one each grain is wider than a pixel.
  vec2 dot_=pixel/max(1.,min(size.y,size.x*1.6)/1150.);
  float all=speck(dot_*.83)+speck(dot_*1.3+300.); vec3 spots=vec3(speck(dot_*.23+70.),speck(dot_*.21+140.)*.6,speck(dot_*.17+210.)*1.2);
  c+=camera*(sqrt(c*c*.004+c*${f(0.0042)}+2e-6)*(all+.45*vec3(speck(dot_*.61+70.),speck(dot_*.57+140.)*.6,speck(dot_*.53+210.)*1.3))+.045*sqrt(c)/(1.+7.*c)*(spots-dot(spots,vec3(.25,.65,.1))));
  c=tone(max(c,0.));
  c=mix(c*12.92,1.055*pow(max(c,1e-5),vec3(1./2.4))-.055,step(.0031308,c));
  // A screen has 256 steps. Which of the two nearest a pixel takes is spread so evenly that no edge between them can be seen; for all three colours alike, or
  // white would be sprinkled with them.
  float r=texelFetch(spread,ivec2(pixel)&${SPREAD - 1},0).r*2.-1.;
  return c+sign(r)*(1.-sqrt(1.-abs(r)))/255.;
}`;
