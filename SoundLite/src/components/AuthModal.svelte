<script lang="ts">
  import { store } from "../stores/app.svelte";
  import { bridge } from "../services/tauriBridge";

  let clientId = $state("");
  let clientSecret = $state("");
  let statusMsg = $state("");
  let loading = $state(false);

  async function startOAuth() {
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
        .then((likes) => (store.likedTracks = likes))
        .catch(() => {});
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

      <p class="modal-text">
        Используется официальный поток <strong>OAuth 2.1 + PKCE</strong>. Пароль от аккаунта не
        вводится в приложении — вход проходит на стороне SoundCloud в браузере (Redirect URI:
        <code>http://127.0.0.1:45821/callback</code>).
      </p>

      <label class="field">
        <span>SoundCloud Client ID</span>
        <input type="text" bind:value={clientId} placeholder="Введите Client ID" />
      </label>

      <label class="field">
        <span>Client Secret (если требуется приложением)</span>
        <input type="password" bind:value={clientSecret} placeholder="Опционально" />
      </label>

      {#if statusMsg}
        <p class="status-note">{statusMsg}</p>
      {/if}

      <div class="modal-actions">
        <button class="secondary-btn" onclick={() => (store.authModalOpen = false)}>Закрыть</button>
        <button class="primary-btn" disabled={loading} onclick={startOAuth}>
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
    width: 440px;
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
