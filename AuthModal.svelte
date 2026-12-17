<script lang="ts">
  import { store } from "../stores/app.svelte";
  import { bridge } from "../services/tauriBridge";

  let mode = $state<"relay" | "direct">("relay");
  let relayUrl = $state("");
  let clientId = $state("");
  let clientSecret = $state("");
  let statusMsg = $state("");
  let loading = $state(false);

  async function onAuthenticated(profile: Awaited<ReturnType<typeof bridge.scStartRelayOAuth>>) {
    store.profile = profile;
    store.auth = {
      isAuthenticated: true,
      username: profile.username,
      avatarUrl: profile.avatarUrl,
      clientIdConfigured: true,
    };
    store.authModalOpen = false;
    statusMsg = "";
    bridge
      .scGetLikes()
      .then((likes) => {
        store.likedTracks = likes;
        if (store.feedTracks.length === 0) store.feedTracks = likes;
      })
      .catch(() => {});
  }

  async function startRelayOAuth() {
    if (!relayUrl.trim()) {
      statusMsg = "Укажите адрес вашего сервера авторизации (Auth Relay).";
      return;
    }
    loading = true;
    statusMsg = "Открываю браузер для входа в SoundCloud...";
    try {
      const profile = await bridge.scStartRelayOAuth(relayUrl.trim());
      await onAuthenticated(profile);
    } catch (err) {
      statusMsg = String(err);
    } finally {
      loading = false;
    }
  }

  async function startDirectOAuth() {
    if (!clientId.trim()) {
      statusMsg = "Укажите Client ID приложения SoundCloud.";
      return;
    }
    loading = true;
    statusMsg = "Открываю браузер для входа в SoundCloud...";
    try {
      const profile = await bridge.scStartOAuth(
        clientId.trim(),
        clientSecret.trim() ? clientSecret.trim() : undefined
      );
      await onAuthenticated(profile);
    } catch (err) {
      statusMsg = String(err);
    } finally {
      loading = false;
    }
  }
</script>

{#if store.authModalOpen}
  <div class="modal-backdrop" role="dialog" aria-modal="true" aria-label="Вход в аккаунт SoundCloud">
    <div class="modal-card">
      <div class="modal-header">
        <h2>Вход в аккаунт SoundCloud</h2>
        <button class="close-btn" onclick={() => (store.authModalOpen = false)}>✕</button>
      </div>

      <div class="mode-tabs">
        <button
          class="tab"
          class:active={mode === "relay"}
          onclick={() => {
            mode = "relay";
            statusMsg = "";
          }}
        >
          Через сервер (для друзей)
        </button>
        <button
          class="tab"
          class:active={mode === "direct"}
          onclick={() => {
            mode = "direct";
            statusMsg = "";
          }}
        >
          Свой Client ID
        </button>
      </div>

      {#if mode === "relay"}
        <p class="modal-text">
          <strong>Client ID</strong> и <strong>Client Secret</strong> хранятся на вашем сервере
          авторизации (<code>auth-relay/worker.js</code>), поэтому друзья могут входить без своих
          ключей.
        </p>
        <label class="field">
          <span>Адрес Auth Relay сервера</span>
          <input
            type="text"
            bind:value={relayUrl}
            placeholder="https://soundlite-auth-relay.example.workers.dev"
          />
        </label>
      {:else}
        <p class="modal-text">
          Прямой поток <strong>OAuth 2.1 + PKCE</strong>. В настройках приложения SoundCloud укажите
          Redirect URI: <code>http://127.0.0.1:45821/callback</code>.
        </p>
        <label class="field">
          <span>SoundCloud Client ID</span>
          <input type="text" bind:value={clientId} placeholder="Введите Client ID" />
        </label>
        <label class="field">
          <span>Client Secret</span>
          <input type="password" bind:value={clientSecret} placeholder="Введите Client Secret" />
        </label>
      {/if}

      {#if statusMsg}
        <p class="status-note">{statusMsg}</p>
      {/if}

      <div class="modal-actions">
        <button class="secondary-btn" onclick={() => (store.authModalOpen = false)}>Закрыть</button>
        <button
          class="primary-btn"
          disabled={loading}
          onclick={mode === "relay" ? startRelayOAuth : startDirectOAuth}
        >
          {loading ? "Ожидание браузера..." : "Войти через браузер"}
        </button>
      </div>
    </div>
  </div>
{/if}

<style>
  .modal-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.72);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 50;
  }

  .modal-card {
    width: 460px;
    max-width: calc(100vw - 32px);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }

  .modal-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .modal-header h2 {
    margin: 0;
    font-size: 17px;
  }

  .mode-tabs {
    display: flex;
    gap: 8px;
  }

  .tab {
    flex: 1;
    height: 32px;
    border-radius: var(--radius-pill);
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
    font-size: 12.5px;
  }

  .tab.active {
    background: var(--accent-soft);
    border-color: var(--border-accent);
    color: var(--text-primary);
  }

  .close-btn {
    width: 28px;
    height: 28px;
    border-radius: 6px;
    color: var(--text-secondary);
  }

  .close-btn:hover {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .modal-text {
    margin: 0;
    font-size: 13px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  code {
    font-size: 11.5px;
    background: var(--bg-root);
    padding: 1px 5px;
    border-radius: 4px;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
    color: var(--text-secondary);
  }

  .field input {
    height: 36px;
    padding: 0 10px;
    border-radius: var(--radius-sm);
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
    outline: none;
  }

  .field input:focus {
    border-color: var(--accent);
  }

  .status-note {
    margin: 0;
    font-size: 12px;
    color: var(--warning);
  }

  .modal-actions {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 4px;
  }

  .primary-btn {
    padding: 8px 16px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    font-size: 13px;
  }

  .primary-btn:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .secondary-btn {
    padding: 8px 16px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-size: 13px;
  }
</style>
