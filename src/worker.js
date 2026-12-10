import { DurableObject } from "cloudflare:workers";

const CACHE_TTL_SECONDS = 1800;
const USER_AGENT = "porterm-portfolio/1.0 (https://haru.st)";
const SEVEN_DAYS_SECONDS = 7 * 24 * 60 * 60;
const MAX_LISTENS_PER_REQUEST = 1000;
const MAX_ITEMS = 5;

export class DailyVisitorCounter extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    ctx.blockConcurrencyWhile(async () => {
      this.ctx.storage.sql.exec(`
        CREATE TABLE IF NOT EXISTS stats (
          id INTEGER PRIMARY KEY CHECK (id = 1),
          count INTEGER NOT NULL DEFAULT 0
        );
        INSERT OR IGNORE INTO stats (id, count) VALUES (1, 0);
      `);
    });
  }

  async incrementAndGet() {
    const row = this.ctx.storage.sql
      .exec("UPDATE stats SET count = count + 1 WHERE id = 1 RETURNING count")
      .one();
    return row.count;
  }

  async getCount() {
    const row = this.ctx.storage.sql
      .exec("SELECT count FROM stats WHERE id = 1")
      .one();
    return row.count;
  }
}

function getTodayJstKey() {
  return new Intl.DateTimeFormat("en-CA", {
    timeZone: "Asia/Tokyo",
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
  }).format(new Date());
}

async function handleDailyVisit(request, env) {
  if (!env.DAILY_COUNTER) {
    return jsonResponse(
      { error: "DAILY_COUNTER Durable Object binding is not configured." },
      503,
      { "Cache-Control": "no-store" }
    );
  }

  const date = getTodayJstKey();
  const id = env.DAILY_COUNTER.idFromName(date);
  const stub = env.DAILY_COUNTER.get(id);

  try {
    if (request.method === "GET") {
      const total = await stub.getCount();
      return jsonResponse({ date, total }, 200, { "Cache-Control": "no-store" });
    }

    if (request.method === "POST") {
      const count = await stub.incrementAndGet();
      return jsonResponse(
        { date, visitor_number: count, total: count },
        200,
        { "Cache-Control": "no-store" }
      );
    }

    return jsonResponse({ error: "Method not allowed" }, 405, {
      Allow: "GET, POST",
      "Cache-Control": "no-store",
    });
  } catch (err) {
    return jsonResponse(
      { error: err instanceof Error ? err.message : "Failed to update visitor counter" },
      500,
      { "Cache-Control": "no-store" }
    );
  }
}

function jsonResponse(body, status = 200, extraHeaders = {}) {
  return new Response(JSON.stringify(body), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      ...extraHeaders,
    },
  });
}

function buildUserProfileUrl(user) {
  return `https://listenbrainz.org/user/${encodeURIComponent(user)}/`;
}

function buildCoverArtUrl(mbidMapping) {
  const caaReleaseMbid = mbidMapping?.caa_release_mbid?.trim();
  const caaId = mbidMapping?.caa_id;
  if (!caaReleaseMbid) return null;
  if (typeof caaId !== "number" && (typeof caaId !== "string" || !caaId.trim())) {
    return null;
  }
  return `https://coverartarchive.org/release/${encodeURIComponent(caaReleaseMbid)}/${encodeURIComponent(String(caaId))}-250.jpg`;
}

function pickArtistMbid(mbidMapping, artistName) {
  const lowerName = artistName.toLowerCase();
  if (Array.isArray(mbidMapping?.artists)) {
    const exactMatch = mbidMapping.artists.find(
      (entry) => entry?.artist_credit_name?.trim().toLowerCase() === lowerName
    );
    if (exactMatch?.artist_mbid?.trim()) {
      return exactMatch.artist_mbid.trim();
    }
    const firstMapped = mbidMapping.artists.find((entry) => entry?.artist_mbid?.trim());
    if (firstMapped?.artist_mbid?.trim()) {
      return firstMapped.artist_mbid.trim();
    }
  }
  if (Array.isArray(mbidMapping?.artist_mbids)) {
    const firstId = mbidMapping.artist_mbids.find((id) => typeof id === "string" && id.trim());
    if (firstId) return firstId.trim();
  }
  return null;
}

function buildTrackUrl(trackEntry, user) {
  if (trackEntry.releaseMbid) {
    return `https://listenbrainz.org/release/${encodeURIComponent(trackEntry.releaseMbid)}/`;
  }
  if (trackEntry.recordingMbid) {
    return `https://musicbrainz.org/recording/${encodeURIComponent(trackEntry.recordingMbid)}`;
  }
  return buildUserProfileUrl(user);
}

function buildArtistUrl(artistEntry, user) {
  if (artistEntry.artistMbid) {
    return `https://listenbrainz.org/artist/${encodeURIComponent(artistEntry.artistMbid)}/`;
  }
  return buildUserProfileUrl(user);
}

async function fetchItunesArtwork(term, entity = "song") {
  try {
    const params = new URLSearchParams({
      term,
      media: "music",
      entity,
      country: "JP",
      limit: "1",
    });
    const resp = await fetch(`https://itunes.apple.com/search?${params.toString()}`, {
      headers: { "User-Agent": USER_AGENT },
    });
    if (!resp.ok) return null;
    const data = await resp.json();
    const rawUrl = data?.results?.[0]?.artworkUrl100;
    if (!rawUrl) return null;
    return rawUrl.replace("100x100bb", "300x300bb");
  } catch {
    return null;
  }
}

async function fetchDeezerArtistImage(artistName) {
  try {
    const params = new URLSearchParams({
      q: artistName,
      limit: "1",
    });
    const resp = await fetch(`https://api.deezer.com/search/artist?${params.toString()}`, {
      headers: { "User-Agent": USER_AGENT },
    });
    if (!resp.ok) return null;
    const data = await resp.json();
    const artist = data?.data?.[0];
    if (!artist) return null;
    const candidate = artist.picture_medium || artist.picture_big || artist.picture || null;
    if (!candidate || candidate.includes("/images/artist//")) return null;
    return candidate;
  } catch {
    return null;
  }
}

async function resolveTrackArtwork(trackEntry) {
  if (trackEntry.caaArtworkUrl) return trackEntry.caaArtworkUrl;
  return await fetchItunesArtwork(`${trackEntry.artist} ${trackEntry.name}`, "song");
}

async function resolveArtistImage(artistName) {
  const fromDeezer = await fetchDeezerArtistImage(artistName);
  if (fromDeezer) return fromDeezer;

  return await fetchItunesArtwork(artistName, "album");
}

async function fetchWeeklyListens(user, minTs) {
  const params = new URLSearchParams({
    min_ts: String(minTs),
    count: String(MAX_LISTENS_PER_REQUEST),
  });

  const resp = await fetch(
    `https://api.listenbrainz.org/1/user/${encodeURIComponent(user)}/listens?${params.toString()}`,
    {
      headers: {
        "User-Agent": USER_AGENT,
        Accept: "application/json",
      },
    }
  );

  if (!resp.ok) {
    const errBody = await resp.json().catch(() => null);
    throw new Error(errBody?.error || `ListenBrainz API returned status ${resp.status}`);
  }

  const data = await resp.json();
  return Array.isArray(data?.payload?.listens) ? data.payload.listens : [];
}

function aggregateWeeklyListens(listens, minTs) {
  const trackMap = new Map();
  const artistMap = new Map();

  for (const listen of listens) {
    const listenedAt = Number(listen?.listened_at ?? 0);
    if (listenedAt > 0 && listenedAt < minTs) {
      continue;
    }

    const trackMetadata = listen?.track_metadata;
    const name = trackMetadata?.track_name?.trim();
    const artist = trackMetadata?.artist_name?.trim();
    const mbidMapping = trackMetadata?.mbid_mapping;

    if (name && artist) {
      const trackKey = `${artist.toLowerCase()}\u0000${name.toLowerCase()}`;
      const caaArtworkUrl = buildCoverArtUrl(mbidMapping);
      const releaseMbid =
        mbidMapping?.release_mbid?.trim() || mbidMapping?.caa_release_mbid?.trim() || null;
      const recordingMbid = mbidMapping?.recording_mbid?.trim() || null;

      const existingTrack = trackMap.get(trackKey);
      if (existingTrack) {
        existingTrack.playcount += 1;
        existingTrack.latestListenedAt = Math.max(existingTrack.latestListenedAt, listenedAt);
        if (!existingTrack.caaArtworkUrl && caaArtworkUrl) {
          existingTrack.caaArtworkUrl = caaArtworkUrl;
        }
        if (!existingTrack.releaseMbid && releaseMbid) {
          existingTrack.releaseMbid = releaseMbid;
        }
        if (!existingTrack.recordingMbid && recordingMbid) {
          existingTrack.recordingMbid = recordingMbid;
        }
      } else {
        trackMap.set(trackKey, {
          name,
          artist,
          playcount: 1,
          latestListenedAt: listenedAt,
          caaArtworkUrl,
          releaseMbid,
          recordingMbid,
        });
      }
    }

    if (artist) {
      const artistKey = artist.toLowerCase();
      const artistMbid = pickArtistMbid(mbidMapping, artist);

      const existingArtist = artistMap.get(artistKey);
      if (existingArtist) {
        existingArtist.playcount += 1;
        existingArtist.latestListenedAt = Math.max(existingArtist.latestListenedAt, listenedAt);
        if (!existingArtist.artistMbid && artistMbid) {
          existingArtist.artistMbid = artistMbid;
        }
      } else {
        artistMap.set(artistKey, {
          name: artist,
          playcount: 1,
          latestListenedAt: listenedAt,
          artistMbid,
        });
      }
    }
  }

  const byRank = (a, b) =>
    b.playcount - a.playcount ||
    b.latestListenedAt - a.latestListenedAt ||
    a.name.localeCompare(b.name);

  return {
    topTracks: Array.from(trackMap.values()).sort(byRank).slice(0, MAX_ITEMS),
    topArtists: Array.from(artistMap.values()).sort(byRank).slice(0, MAX_ITEMS),
  };
}

async function handleWeeklyMusic(request, env, ctx) {
  if (request.method !== "GET") {
    return jsonResponse({ error: "Method not allowed" }, 405, { Allow: "GET" });
  }

  const user = env.LISTENBRAINZ_USER?.trim();

  if (!user) {
    return jsonResponse(
      {
        error: "ListenBrainz username is not configured (LISTENBRAINZ_USER).",
      },
      503,
      { "Cache-Control": "no-store" }
    );
  }

  const cache = caches.default;
  const cacheKey = new Request(new URL("/api/music", request.url).toString(), {
    method: "GET",
  });
  const cached = await cache.match(cacheKey);
  if (cached) {
    return cached;
  }

  try {
    const minTs = Math.floor(Date.now() / 1000) - SEVEN_DAYS_SECONDS;
    const listens = await fetchWeeklyListens(user, minTs);
    const { topTracks, topArtists } = aggregateWeeklyListens(listens, minTs);

    const [tracks, artists] = await Promise.all([
      Promise.all(
        topTracks.map(async (entry, index) => ({
          rank: index + 1,
          name: entry.name,
          artist: entry.artist,
          playcount: entry.playcount,
          url: buildTrackUrl(entry, user),
          artwork_url: await resolveTrackArtwork(entry),
        }))
      ),
      Promise.all(
        topArtists.map(async (entry, index) => ({
          rank: index + 1,
          name: entry.name,
          playcount: entry.playcount,
          url: buildArtistUrl(entry, user),
          image_url: await resolveArtistImage(entry.name),
        }))
      ),
    ]);

    const response = jsonResponse(
      {
        user,
        period: "7day",
        tracks,
        artists,
      },
      200,
      {
        "Cache-Control": `public, max-age=${CACHE_TTL_SECONDS}`,
      }
    );

    ctx.waitUntil(cache.put(cacheKey, response.clone()));
    return response;
  } catch (err) {
    return jsonResponse(
      { error: err instanceof Error ? err.message : "Failed to fetch ListenBrainz music data" },
      502,
      { "Cache-Control": "no-store" }
    );
  }
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    if (url.pathname === "/api/music") {
      return handleWeeklyMusic(request, env, ctx);
    }
    if (url.pathname === "/api/visit") {
      return handleDailyVisit(request, env);
    }
    return env.ASSETS.fetch(request);
  },
};
