import { discard } from "./storage";
import * as store from "./store";

const BATCH = 100;
const ROUNDS = 10;

/**
 * Deletes shares whose links have run out, files and all. The bucket's own
 * rules clear free shares after 14 days, but a link can be set to run out
 * sooner, and uploads that never finished leave rows behind.
 */
export async function sweep() {
  for (let round = 0; round < ROUNDS; round++) {
    const shares = await store.expired(BATCH);
    if (shares.length === 0) return;
    await Promise.all(
      shares.map((share) => discard(share).catch((error) => console.error(`Couldn't delete share ${share.id}`, error))),
    );
    await store.forget(shares.map((share) => share.id));
    if (shares.length < BATCH) return;
  }
}
