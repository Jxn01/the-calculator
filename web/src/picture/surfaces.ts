// How desk, case, keys and glass look from near: every scratch and all the dirt. That is worked out once, by tools/surfaces, and kept in pictures.
import { f } from "./measures.ts";

/** What the pictures show, in millimetres; the middle of the calculator is in the middle of both. */
export const DESK_SIZE = [400, 240] as const, CASE_SIZE = [76, 131] as const;
/** The steepest slope that a picture can hold. They are kept as roots, for what is nearly flat needs the finest steps. */
export const STEEP = 1.5;

/** The names of the pictures: the colours of each surface, and then its slopes with, in the third colour, how rough it is, or how milky where it is glass. */
export const NAMES = ["deskColor", "deskFine", "caseColor", "caseFine"] as const;
export type Surfaces = readonly ImageBitmap[];
const FILES = ["desk-color.avif", "desk-fine.avif", "case-color.avif", "case-fine.avif"];

export async function fetchSurfaces(folder: string): Promise<Surfaces> {
  return Promise.all(FILES.map(async (name) => {
    const answer = await fetch(folder + name);
    if (!answer.ok) throw new Error(`${name}: ${answer.status}`);
    // The numbers as they are: a browser would fit them to its screen.
    return createImageBitmap(await answer.blob(), { colorSpaceConversion: "none", premultiplyAlpha: "none" });
  }));
}

/** Needs the uniform view. */
export const READ = /* glsl */ `
uniform sampler2D ${NAMES.join(", ")};
struct Skin { vec3 col; vec2 slope; float third; };  // third: how rough it is; on glass, how much of what lies below is hidden by what lies on it
Skin skinAt(sampler2D colors, sampler2D fine, vec2 p, vec2 size_) {
  vec2 at=vec2(.5+p.x/size_.x,.5-p.y/size_.y); float lod=max(log2(view.z*float(textureSize(colors,0).x)/size_.x)-.5,0.);
  vec3 v=textureLod(fine,at,lod).rgb; vec2 s=v.rg*2.-1.;
  return Skin(textureLod(colors,at,lod).rgb,s*abs(s)*${f(STEEP)},v.b);
}
Skin deskAt(vec2 p) { return skinAt(deskColor,deskFine,p,vec2(${DESK_SIZE.map(f).join(",")})); }
Skin caseAt(vec2 p) { return skinAt(caseColor,caseFine,p,vec2(${CASE_SIZE.map(f).join(",")})); }
`;
