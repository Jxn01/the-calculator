// The recordings: files of their own, fetched when the page already answers.

/** Samples a second, of the recordings and of everything that is played. */
export const RATE = 48000;
/** Within so many samples every file begins with a click, because no two browsers agree on where an mp3 begins. */
const CLICK = 0.11 * RATE;

/** The sound, from the click on, and what the file says about it. Loud: how loud its usual take is, in decibels, on one scale for all files. */
export interface Takes<T> { data: Float32Array; about: T & { loud: number } }

export async function fetchTakes<T>(url: string): Promise<Takes<T>> {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  const bytes = await answer.arrayBuffer(), about = told<T>(new Uint8Array(bytes));
  const data = (await new OfflineAudioContext(1, 1, RATE).decodeAudioData(bytes)).getChannelData(0);
  let click = 0;
  for (let i = 0; i < CLICK; i++) if (Math.abs(data[i]!) > Math.abs(data[click]!)) click = i;
  return { data: data.subarray(click), about };
}

/** The comment at the start of a file: where in it everything is, in samples from the click. */
export function told<T>(bytes: Uint8Array): T & { loud: number } {
  const text = String.fromCharCode(...bytes.subarray(0, 8192)), from = text.indexOf('{"');
  return JSON.parse(text.slice(from, text.indexOf("}", from) + 1)) as T & { loud: number };
}

/** What takes a set of recordings to a loudness. */
export const gainTo = (decibels: number, { loud }: { loud: number }): number => 10 ** ((decibels - loud) / 20);
