const LOCAL_CALLBACK = "http://127.0.0.1:45821/callback";
const SC_AUTHORIZE_URL = "https://secure.soundcloud.com/authorize";
const SC_TOKEN_URL = "https://secure.soundcloud.com/oauth/token";

const ALLOWED_PROXY_HOSTS = new Set([
  "api.soundcloud.com",
  "api-v2.soundcloud.com",
  "cf-media.sndcdn.com",
  "cf-hls-media.sndcdn.com",
  "playback.media-streaming.soundcloud.cloud",
  "i1.sndcdn.com",
  "a1.sndcdn.com",
]);

function jsonResponse(data, status = 200) {
  return new Response(JSON.stringify(data), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "Cache-Control": "no-store",
    },
  });
}

export default {
  async fetch(request, env) {
    const url = new URL(request.url);

    if (request.method === "GET" && url.pathname === "/health") {
      return jsonResponse({ ok: true, service: "soundlite-auth-relay", proxy: true });
    }

    // 1. Desktop app opens this URL in the user's browser
    if (request.method === "GET" && url.pathname === "/auth/login") {
      const codeChallenge = url.searchParams.get("code_challenge");
      const state = url.searchParams.get("state");
      const clientId = (env.SC_CLIENT_ID || "").trim();
      const redirectUri = (env.SC_REDIRECT_URI || "").trim();

      if (!codeChallenge || !state) {
        return jsonResponse({ error: "Missing code_challenge or state" }, 400);
      }
      if (!clientId || !redirectUri) {
        return jsonResponse({ error: "Relay is not configured" }, 500);
      }

      const authUrl = new URL(SC_AUTHORIZE_URL);
      authUrl.searchParams.set("client_id", clientId);
      authUrl.searchParams.set("redirect_uri", redirectUri);
      authUrl.searchParams.set("response_type", "code");
      authUrl.searchParams.set("code_challenge", codeChallenge);
      authUrl.searchParams.set("code_challenge_method", "S256");
      authUrl.searchParams.set("state", state);

      return Response.redirect(authUrl.toString(), 302);
    }

    // 2. SoundCloud redirects here; forward code & state to local SoundLite listener
    if (request.method === "GET" && url.pathname === "/auth/callback") {
      const code = url.searchParams.get("code");
      const state = url.searchParams.get("state");
      const error = url.searchParams.get("error");

      const localUrl = new URL(LOCAL_CALLBACK);
      if (error) {
        localUrl.searchParams.set("error", error);
      } else if (code && state) {
        localUrl.searchParams.set("code", code);
        localUrl.searchParams.set("state", state);
      } else {
        return jsonResponse({ error: "Missing authorization code or state" }, 400);
      }

      return Response.redirect(localUrl.toString(), 302);
    }

    // 3. Exchange authorization code for tokens
    if (request.method === "POST" && url.pathname === "/auth/token") {
      let body;
      try {
        body = await request.json();
      } catch {
        return jsonResponse({ error: "Invalid JSON body" }, 400);
      }

      const code = (body.code || "").trim();
      const codeVerifier = (body.code_verifier || "").trim();
      if (!code || !codeVerifier) {
        return jsonResponse({ error: "Missing code or code_verifier" }, 400);
      }

      const clientId = (env.SC_CLIENT_ID || "").trim();
      const clientSecret = (env.SC_CLIENT_SECRET || "").trim();
      const redirectUri = (env.SC_REDIRECT_URI || "").trim();

      const form = new URLSearchParams({
        grant_type: "authorization_code",
        client_id: clientId,
        client_secret: clientSecret,
        redirect_uri: redirectUri,
        code_verifier: codeVerifier,
        code,
      });

      const scResp = await fetch(SC_TOKEN_URL, {
        method: "POST",
        headers: {
          "Accept": "application/json; charset=utf-8",
          "Content-Type": "application/x-www-form-urlencoded",
        },
        body: form.toString(),
      });

      const text = await scResp.text();
      if (!scResp.ok) {
        return jsonResponse(
          {
            error: "token_exchange_failed",
            sc_status: scResp.status,
            sc_body: text,
            redirect_uri_used: redirectUri,
          },
          scResp.status
        );
      }

      return new Response(text, {
        status: scResp.status,
        headers: {
          "Content-Type": "application/json; charset=utf-8",
          "Cache-Control": "no-store",
        },
      });
    }

    // 4. Refresh expired access token without exposing Client Secret
    if (request.method === "POST" && url.pathname === "/auth/refresh") {
      let body;
      try {
        body = await request.json();
      } catch {
        return jsonResponse({ error: "Invalid JSON body" }, 400);
      }

      const refreshToken = (body.refresh_token || "").trim();
      if (!refreshToken) {
        return jsonResponse({ error: "Missing refresh_token" }, 400);
      }

      const form = new URLSearchParams({
        grant_type: "refresh_token",
        client_id: (env.SC_CLIENT_ID || "").trim(),
        client_secret: (env.SC_CLIENT_SECRET || "").trim(),
        refresh_token: refreshToken,
      });

      const scResp = await fetch(SC_TOKEN_URL, {
        method: "POST",
        headers: {
          "Accept": "application/json; charset=utf-8",
          "Content-Type": "application/x-www-form-urlencoded",
        },
        body: form.toString(),
      });

      const text = await scResp.text();
      return new Response(text, {
        status: scResp.status,
        headers: {
          "Content-Type": "application/json; charset=utf-8",
          "Cache-Control": "no-store",
        },
      });
    }

    // 5. Optional allowlisted proxy for SoundCloud API & Audio Streams (works without VPN)
    if (request.method === "GET" && url.pathname === "/proxy") {
      const targetRaw = url.searchParams.get("url");
      if (!targetRaw) {
        return jsonResponse({ error: "Missing url param" }, 400);
      }
      let target;
      try {
        target = new URL(targetRaw);
      } catch {
        return jsonResponse({ error: "Invalid target url" }, 400);
      }

      const hostOk =
        ALLOWED_PROXY_HOSTS.has(target.hostname) ||
        target.hostname.endsWith(".sndcdn.com") ||
        target.hostname.endsWith(".soundcloud.cloud");

      if (target.protocol !== "https:" || !hostOk) {
        return jsonResponse({ error: "Target host not allowed" }, 403);
      }

      const fwdHeaders = new Headers();
      const auth = request.headers.get("Authorization");
      if (auth) fwdHeaders.set("Authorization", auth);
      const accept = request.headers.get("Accept");
      if (accept) fwdHeaders.set("Accept", accept);
      const range = request.headers.get("Range");
      if (range) fwdHeaders.set("Range", range);
      fwdHeaders.set("User-Agent", "SoundLite/0.2.0");

      const upstream = await fetch(target.toString(), {
        method: "GET",
        headers: fwdHeaders,
        redirect: "follow",
      });

      const respHeaders = new Headers();
      for (const h of ["content-type", "content-length", "accept-ranges", "content-range"]) {
        const val = upstream.headers.get(h);
        if (val) respHeaders.set(h, val);
      }
      respHeaders.set("Cache-Control", "no-store");

      return new Response(upstream.body, {
        status: upstream.status,
        headers: respHeaders,
      });
    }

    return jsonResponse({ error: "Not found" }, 404);
  },
};
