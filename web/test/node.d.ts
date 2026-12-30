// The few parts of Node the tests use, so that no type package has to be installed.
declare module "node:test" {
  export interface Context {
    mock: { timers: { enable(options: { apis: string[] }): void; tick(ms: number): void }; /** Until the test ends. */ method(of: object, name: string, instead: unknown): void };
  }
  export function test(name: string, body: (t: Context) => void | Promise<void>): void;
}

declare module "node:assert/strict" {
  const assert: {
    equal(actual: unknown, expected: unknown, message?: string): void;
    deepEqual(actual: unknown, expected: unknown, message?: string): void;
    ok(value: unknown, message?: string): void;
    throws(body: () => unknown, message?: string): void;
  };
  export default assert;
}

declare module "node:fs" {
  export function readdirSync(path: URL, options?: { recursive: boolean }): string[];
  export function readFileSync(path: URL, encoding: "utf8"): string;
  export function readFileSync(path: URL): Uint8Array;
}

declare module "node:process" {
  export function cpuUsage(since?: { user: number; system: number }): { user: number; system: number };
}
