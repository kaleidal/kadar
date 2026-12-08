import { discard } from "./storage";
import * as store from "./store";

const BATCH = 100;
const ROUNDS = 10;

/** Deletes shares whose links ran out, and uploads that never finished, files and all. */
export async function sweep() {
  for (let round = 0; round < ROUNDS; round++) {
    const shares = await store.expired(BATCH);
    if (shares.length === 0) return;
    const results = await Promise.allSettled(shares.map(discard));
    const gone = shares.filter((share, index) => {
      const result = results[index]!;
      if (result.status === "rejected") console.error(`Couldn't delete share ${share.id}`, result.reason);
      return result.status === "fulfilled";
    });
    if (gone.length > 0) await store.forget(gone.map((share) => share.id));
    if (shares.length < BATCH) return;
  }
}
