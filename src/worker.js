import { DurableObject } from "cloudflare:workers";

const LASTFM_PLACEHOLDER_HASH = "2a96cbd8b46e442fc41c2b86b821562f";
const CACHE_TTL_SECONDS = 1800;
const USER_AGENT = "porterm-portfolio/1.0 (https://haru.st)";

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

function normalizeArray(maybeArray) {
  if (Array.isArray(maybeArray)) return maybeArray;
  return maybeArray ? [maybeArray] : [];
}

function pickValidLastfmImage(images) {
  if (!Array.isArray(images)) return null;
  const preferredOrder = ["extralarge", "large", "medium", "small"];
  for (const size of preferredOrder) {
    const entry = images.find((img) => img?.size === size);
    const url = entry?.["#text"]?.trim();
    if (url && !url.includes(LASTFM_PLACEHOLDER_HASH)) {
      return url;
    }
  }
  return null;
}

async function fetchTrackInfoArtwork(artist, track, apiKey) {
  try {
    const params = new URLSearchParams({
      method: "track.getInfo",
      artist,
      track,
      api_key: apiKey,
      format: "json",
    });
    const resp = await fetch(`https://ws.audioscrobbler.com/2.0/?${params.toString()}`, {
      headers: { "User-Agent": USER_AGENT },
    });
    if (!resp.ok) return null;
    const data = await resp.json();
    return pickValidLastfmImage(data?.track?.album?.image);
  } catch {
    return null;
  }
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

async function resolveTrackArtwork(rawTrack, artist, name, apiKey) {
  const fromChart = pickValidLastfmImage(rawTrack?.image);
  if (fromChart) return fromChart;

  const fromLastfmInfo = await fetchTrackInfoArtwork(artist, name, apiKey);
  if (fromLastfmInfo) return fromLastfmInfo;

  return await fetchItunesArtwork(`${artist} ${name}`, "song");
}

async function resolveArtistImage(rawArtist, artistName) {
  const fromChart = pickValidLastfmImage(rawArtist?.image);
  if (fromChart) return fromChart;

  const fromDeezer = await fetchDeezerArtistImage(artistName);
  if (fromDeezer) return fromDeezer;

  return await fetchItunesArtwork(artistName, "album");
}

async function fetchLastfmMethod(method, user, apiKey) {
  const params = new URLSearchParams({
    method,
    user,
    api_key: apiKey,
    period: "7day",
    limit: "5",
    format: "json",
  });

  const resp = await fetch(`https://ws.audioscrobbler.com/2.0/?${params.toString()}`, {
    headers: { "User-Agent": USER_AGENT },
  });

  const data = await resp.json().catch(() => null);
  if (data?.error) {
    throw new Error(
      `Last.fm API (${method}) error ${data.error}: ${data.message || "Unknown error"}`
    );
  }
  if (!resp.ok) {
    throw new Error(`Last.fm API (${method}) returned status ${resp.status}`);
  }

  return data;
}

async function handleWeeklyMusic(request, env, ctx) {
  if (request.method !== "GET") {
    return jsonResponse({ error: "Method not allowed" }, 405, { Allow: "GET" });
  }

  const apiKey = env.LASTFM_API_KEY?.trim();
  const user = env.LASTFM_USER?.trim();

  if (!apiKey || !user) {
    return jsonResponse(
      {
        error: "Last.fm credentials are not configured (LASTFM_API_KEY / LASTFM_USER).",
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
    const [topTracksData, topArtistsData] = await Promise.all([
      fetchLastfmMethod("user.gettoptracks", user, apiKey),
      fetchLastfmMethod("user.gettopartists", user, apiKey),
    ]);

    const rawTracks = normalizeArray(topTracksData?.toptracks?.track).slice(0, 5);
    const rawArtists = normalizeArray(topArtistsData?.topartists?.artist).slice(0, 5);

    const [tracks, artists] = await Promise.all([
      Promise.all(
        rawTracks.map(async (item, index) => {
          const name = item?.name || "Unknown Track";
          const artist = item?.artist?.name || item?.artist?.["#text"] || "Unknown Artist";
          const playcount = Number.parseInt(item?.playcount ?? "0", 10) || 0;
          const rank = Number.parseInt(item?.["@attr"]?.rank ?? String(index + 1), 10) || index + 1;
          const url = item?.url || `https://www.last.fm/user/${encodeURIComponent(user)}`;
          const artworkUrl = await resolveTrackArtwork(item, artist, name, apiKey);

          return {
            rank,
            name,
            artist,
            playcount,
            url,
            artwork_url: artworkUrl,
          };
        })
      ),
      Promise.all(
        rawArtists.map(async (item, index) => {
          const name = item?.name || "Unknown Artist";
          const playcount = Number.parseInt(item?.playcount ?? "0", 10) || 0;
          const rank = Number.parseInt(item?.["@attr"]?.rank ?? String(index + 1), 10) || index + 1;
          const url = item?.url || `https://www.last.fm/user/${encodeURIComponent(user)}`;
          const imageUrl = await resolveArtistImage(item, name);

          return {
            rank,
            name,
            playcount,
            url,
            image_url: imageUrl,
          };
        })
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
      { error: err instanceof Error ? err.message : "Failed to fetch Last.fm music data" },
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
