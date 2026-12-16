<script lang="ts">
  import { store } from "../stores/app.svelte";
</script>

<section class="page">
  {#if !store.auth.isAuthenticated || !store.profile}
    <div class="guest-card">
      <h1>Профиль SoundCloud</h1>
      <p>
        Войдите в аккаунт SoundCloud, чтобы видеть статистику профиля, публичные плейлисты,
        подписки и синхронизировать библиотеку.
      </p>
      <button class="primary-btn" onclick={() => (store.authModalOpen = true)}>
        Войти в аккаунт
      </button>
    </div>
  {:else}
    <div class="profile-hero">
      <div class="avatar-box">
        {#if store.profile.avatarUrl}
          <img src={store.profile.avatarUrl} alt={store.profile.username} />
        {:else}
          <span>{store.profile.username.slice(0, 1).toUpperCase()}</span>
        {/if}
      </div>

      <div class="profile-info">
        <div class="badges">
          {#if store.profile.createdAt}
            <span class="badge">{store.profile.createdAt.slice(0, 10)}</span>
          {/if}
          {#if store.profile.city}
            <span class="badge">{store.profile.city}</span>
          {/if}
        </div>
        <h1>{store.profile.username}</h1>
        {#if store.profile.description}
          <p class="bio">{store.profile.description}</p>
        {/if}
        <div class="profile-actions">
          <button class="secondary-btn" onclick={() => store.logout()}>Выйти из аккаунта</button>
        </div>
      </div>
    </div>

    <div class="stats-grid">
      <div class="stat-card">
        <strong>{store.profile.followersCount}</strong>
        <span>Подписчики</span>
      </div>
      <div class="stat-card">
        <strong>{store.profile.followingsCount}</strong>
        <span>Подписки</span>
      </div>
      <div class="stat-card">
        <strong>{store.profile.trackCount}</strong>
        <span>Треки</span>
      </div>
      <div class="stat-card">
        <strong>{store.profile.likesCount}</strong>
        <span>Лайки</span>
      </div>
    </div>
  {/if}
</section>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 18px;
  }

  .guest-card {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 28px;
    max-width: 520px;
  }

  .guest-card h1 {
    margin: 0 0 8px;
    font-size: 22px;
  }

  .guest-card p {
    margin: 0 0 18px;
    color: var(--text-secondary);
    line-height: 1.5;
  }

  .primary-btn {
    padding: 9px 18px;
    border-radius: var(--radius-pill);
    background: var(--accent);
    color: #fff;
    font-weight: 600;
  }

  .secondary-btn {
    padding: 6px 14px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface-hover);
    color: var(--text-primary);
    font-size: 12.5px;
  }

  .profile-hero {
    display: flex;
    align-items: center;
    gap: 20px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-lg);
    padding: 20px;
  }

  .avatar-box {
    width: 96px;
    height: 96px;
    border-radius: 16px;
    background: var(--bg-elevated);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 32px;
    font-weight: 700;
    overflow: hidden;
    flex-shrink: 0;
  }

  .avatar-box img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .badges {
    display: flex;
    gap: 8px;
    margin-bottom: 6px;
  }

  .badge {
    font-size: 11px;
    padding: 3px 8px;
    border-radius: var(--radius-pill);
    background: var(--bg-root);
    border: 1px solid var(--border-subtle);
    color: var(--text-secondary);
  }

  .profile-info h1 {
    margin: 0;
    font-size: 28px;
  }

  .bio {
    margin: 6px 0 0;
    color: var(--text-secondary);
    font-size: 13px;
  }

  .profile-actions {
    margin-top: 10px;
  }

  .stats-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(130px, 1fr));
    gap: 12px;
  }

  .stat-card {
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    border-radius: var(--radius-md);
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .stat-card strong {
    font-size: 20px;
  }

  .stat-card span {
    font-size: 12px;
    color: var(--text-secondary);
  }
</style>
