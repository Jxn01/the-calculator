// What the picture needs of a graphics card, in a file so small that a page can ask before it fetches the picture.

/** What the picture asks of its canvas. */
export const DRAWS: WebGLContextAttributes = {
  alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "high-performance", preserveDrawingBuffer: false,
};

/** Whether a browser draws in software, by the name of what it draws with. That is no use here: it takes seconds a frame. */
export const isSoftware = (renderer: string): boolean => /swiftshader|llvmpipe|softpipe|lavapipe|software|microsoft basic render/i.test(renderer);
