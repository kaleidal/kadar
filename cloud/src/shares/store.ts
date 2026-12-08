import { env } from "cloudflare:workers";
import type { Plan } from "../auth";
import { limits } from "./plans";

export type Share = {
  id: string;
  userId: string;
  title: string;
  game: string | null;
  gameId: string | null;
  recordedAt: number;
  size: number;
  duration: number;
  width: number;
  height: number;
  tier: Plan;
  uploadId: string | null;
  createdAt: number;
  expiresAt: number | null;
  /** How many days the link lasts once uploaded, or null for forever. */
  days: number | null;
};

export type Published = Share & { uploader: string };

const LIVE = "(expiresAt IS NULL OR expiresAt > ?)";

export async function insertWithin(share: Share, storage: number) {
  const result = await env.DB.prepare(
    `INSERT INTO share (id, userId, title, game, gameId, recordedAt, size, duration, width, height, tier, uploadId, createdAt, expiresAt, days)
     SELECT ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
     WHERE (SELECT COALESCE(SUM(size), 0) FROM share WHERE userId = ? AND ${LIVE}) + ? <= ?`,
  )
    .bind(
      share.id,
      share.userId,
      share.title,
      share.game,
      share.gameId,
      share.recordedAt,
      share.size,
      share.duration,
      share.width,
      share.height,
      share.tier,
      share.uploadId,
      share.createdAt,
      share.expiresAt,
      share.days,
      share.userId,
      share.createdAt,
      share.size,
      storage,
    )
    .run();
  return result.meta.changes === 1;
}

export async function used(userId: string) {
  const row = await env.DB.prepare(`SELECT COALESCE(SUM(size), 0) AS used FROM share WHERE userId = ? AND ${LIVE}`)
    .bind(userId, Date.now())
    .first<{ used: number }>();
  return row!.used;
}

export async function list(userId: string) {
  const { results } = await env.DB.prepare(
    `SELECT * FROM share WHERE userId = ? AND uploadId IS NULL AND ${LIVE} ORDER BY createdAt DESC`,
  )
    .bind(userId, Date.now())
    .all<Share>();
  return results;
}

export function owned(id: string, userId: string) {
  return env.DB.prepare(`SELECT * FROM share WHERE id = ? AND userId = ? AND ${LIVE}`)
    .bind(id, userId, Date.now())
    .first<Share>();
}

export function published(id: string) {
  return env.DB.prepare(
    `SELECT share.*, user.name AS uploader FROM share JOIN user ON user.id = share.userId
     WHERE share.id = ? AND share.uploadId IS NULL AND ${LIVE.replaceAll("expiresAt", "share.expiresAt")}`,
  )
    .bind(id, Date.now())
    .first<Published>();
}

export function markReady(id: string, expiresAt: number | null) {
  return env.DB.prepare("UPDATE share SET uploadId = NULL, expiresAt = ? WHERE id = ? RETURNING *")
    .bind(expiresAt, id)
    .first<Share>();
}

export function rename(id: string, userId: string, title: string) {
  return env.DB.prepare(`UPDATE share SET title = ? WHERE id = ? AND userId = ? AND ${LIVE} RETURNING *`)
    .bind(title, id, userId, Date.now())
    .first<Share>();
}

export function remove(id: string, userId: string) {
  return env.DB.prepare("DELETE FROM share WHERE id = ? AND userId = ? RETURNING *").bind(id, userId).first<Share>();
}

export async function all(userId: string) {
  const { results } = await env.DB.prepare("SELECT * FROM share WHERE userId = ?").bind(userId).all<Share>();
  return results;
}

/** Free shares set to last as long as the free plan allows, which upgrading makes permanent. */
export async function expiring(userId: string) {
  const { results } = await env.DB.prepare(
    `SELECT * FROM share WHERE userId = ? AND tier = 'free' AND uploadId IS NULL AND days >= ? AND ${LIVE}`,
  )
    .bind(userId, limits.free.days, Date.now())
    .all<Share>();
  return results;
}

export function makePermanent(id: string) {
  return env.DB.prepare("UPDATE share SET tier = 'paid', expiresAt = NULL, days = NULL WHERE id = ?").bind(id).run();
}

export async function expired(limit: number) {
  const { results } = await env.DB.prepare("SELECT * FROM share WHERE expiresAt IS NOT NULL AND expiresAt <= ? LIMIT ?")
    .bind(Date.now(), limit)
    .all<Share>();
  return results;
}

export function forget(ids: string[]) {
  return env.DB.prepare(`DELETE FROM share WHERE id IN (${ids.map(() => "?").join(", ")})`)
    .bind(...ids)
    .run();
}

export async function tierOf(id: string) {
  const row = await env.DB.prepare(`SELECT tier FROM share WHERE id = ? AND uploadId IS NULL AND ${LIVE}`)
    .bind(id, Date.now())
    .first<{ tier: Plan }>();
  return row?.tier;
}
