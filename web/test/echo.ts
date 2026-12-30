// An engine that answers every entry with the entry itself. Both `alloc` and `eval` grow the memory, which detaches every earlier view of it:
//
//   (memory (export "memory") 1)
//   (func (export "alloc") (param i32) (result i32) (i32.shl (memory.grow (i32.const 1)) (i32.const 16)))
//   (func (export "eval") (param $ptr i32) (param $len i32) (param i32 i32 f64) (result i32)
//     (drop (memory.grow (i32.const 1))) (global.set $out (local.get $len)) (local.get $ptr))
//   (func (export "out_len") (result i32) (global.get $out))
//   (func (export "reset"))
export const ECHO =
  "AGFzbQEAAAABFgRgAX8Bf2AFf39/f3wBf2AAAX9gAAADBQQAAQIDBQMBAAEGBgF/AUEACwcrBQZtZW1vcnkCAAVhbGxvYwAABGV2YWwAAQdvdXRfbGVu" +
  "AAIFcmVzZXQAAwohBAkAQQFAAEEQdAsNAEEBQAAaIAEkACAACwQAIwALAgAL";

export function echo(): WebAssembly.Module {
  return new WebAssembly.Module(Uint8Array.from(atob(ECHO), (c) => c.charCodeAt(0)));
}
