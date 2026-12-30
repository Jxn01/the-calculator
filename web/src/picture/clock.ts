// What a frame takes on the graphics card, where it can tell: the answer is there only some frames later.

export class Clock<Work> {
  private readonly gl: WebGL2RenderingContext;
  private readonly timer: { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number } | null;
  private readonly asked: { query: WebGLQuery; work: Work }[] = [];

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.timer = gl.getExtension("EXT_disjoint_timer_query_webgl2") as { TIME_ELAPSED_EXT: number; GPU_DISJOINT_EXT: number } | null;
  }

  /** Whether this card can tell. */
  get tells(): boolean { return !!this.timer; }
  /** How many answers are still to come. */
  get waits(): number { return this.asked.length; }

  /** Draws, and has it timed. */
  time(draw: () => Work): Work {
    const { gl, timer, asked } = this, query = timer && asked.length < 8 ? gl.createQuery() : null;
    if (query) gl.beginQuery(timer!.TIME_ELAPSED_EXT, query);
    const work = draw();
    if (query) {
      gl.endQuery(timer!.TIME_ELAPSED_EXT);
      // Sent at once: after a small frame it would lie there until the next one, and the clock would run on.
      gl.flush();
      asked.push({ query, work });
    }
    return work;
  }

  /** Tells what is known by now of earlier frames, in milliseconds. */
  told(tell: (ms: number, work: Work) => void): void {
    const { gl, timer, asked } = this;
    while (asked[0] && gl.getQueryParameter(asked[0].query, gl.QUERY_RESULT_AVAILABLE)) {
      const { query, work } = asked.shift()!;
      if (!gl.getParameter(timer!.GPU_DISJOINT_EXT)) tell((gl.getQueryParameter(query, gl.QUERY_RESULT) as number) / 1e6, work);
      gl.deleteQuery(query);
    }
  }
}
