const LOCAL_CALLBACK = "http://127.0.0.1:45821/callback";
const SC_AUTHORIZE_URL = "https://secure.soundcloud.com/authorize";
const SC_TOKEN_URL = "https://secure.soundcloud.com/oauth/token";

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
      return jsonResponse({ ok: true, service: "soundlite-auth-relay" });
    }

    // 1. Desktop app opens this URL in the user's browser
    if (request.method === "GET" && url.pathname === "/auth/login") {
      const codeChallenge = url.searchParams.get("code_challenge");
      const state = url.searchParams.get("state");

      if (!codeChallenge || !state) {
        return jsonResponse({ error: "Missing code_challenge or state" }, 400);
      }
      if (!env.SC_CLIENT_ID || !env.SC_REDIRECT_URI) {
        return jsonResponse({ error: "Relay is not configured" }, 500);
      }

      const authUrl = new URL(SC_AUTHORIZE_URL);
      authUrl.searchParams.set("client_id", env.SC_CLIENT_ID);
      authUrl.searchParams.set("redirect_uri", env.SC_REDIRECT_URI);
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

    // 3. Desktop app exchanges authorization code for tokens (secret stays on server)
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

      const form = new URLSearchParams({
        grant_type: "authorization_code",
        client_id: env.SC_CLIENT_ID,
        client_secret: env.SC_CLIENT_SECRET,
        redirect_uri: env.SC_REDIRECT_URI,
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
        client_id: env.SC_CLIENT_ID,
        client_secret: env.SC_CLIENT_SECRET,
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

    return jsonResponse({ error: "Not found" }, 404);
  },
};
