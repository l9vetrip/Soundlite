<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { store } from "./stores/app.svelte";
  import PlayerBar from "./components/PlayerBar.svelte";
  import QueueDrawer from "./components/QueueDrawer.svelte";
  import AuthModal from "./components/AuthModal.svelte";
  import HomePage from "./pages/HomePage.svelte";
  import SearchPage from "./pages/SearchPage.svelte";
  import LibraryPage from "./pages/LibraryPage.svelte";
  import ProfilePage from "./pages/ProfilePage.svelte";
  import SettingsPage from "./pages/SettingsPage.svelte";

  let sidebarCollapsed = $state(false);
  let searchInputEl: HTMLInputElement | undefined = $state();

  const appWindow = getCurrentWindow();

  onMount(() => {
    store.hydrateFromDb();
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        store.navigate("search");
        searchInputEl?.focus();
      } else if (
        e.code === "Space" &&
        document.activeElement?.tagName !== "INPUT" &&
        document.activeElement?.tagName !== "TEXTAREA"
      ) {
        e.preventDefault();
        store.togglePlay();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  });

  function handleSearchSubmit(e: SubmitEvent) {
    e.preventDefault();
    store.executeSearch(store.searchQuery);
    store.navigate("search");
  }

  function minimizeWindow() {
    appWindow.minimize().catch(() => {});
  }

  function toggleMaximize() {
    appWindow.toggleMaximize().catch(() => {});
  }

  function closeToTray() {
    if (store.settings.minimizeToTray) {
      invoke("hide_to_tray").catch(() => appWindow.close());
    } else {
      appWindow.close().catch(() => {});
    }
  }
</script>

<div
  class="shell"
  class:sidebar-collapsed={sidebarCollapsed}
  style="zoom: {store.settings.uiScale};"
>
  <header class="titlebar" data-tauri-drag-region>
    <div class="titlebar-left" data-tauri-drag-region>
      <div class="brand">
        <span class="brand-badge" aria-hidden="true">
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor">
            <rect x="2" y="10" width="3" height="9" rx="1.5" />
            <rect x="7" y="6" width="3" height="13" rx="1.5" />
            <rect x="12" y="4" width="3" height="15" rx="1.5" />
            <rect x="17" y="8" width="3" height="11" rx="1.5" />
          </svg>
        </span>
        <span class="brand-name">SoundLite</span>
      </div>

      <div class="nav-history">
        <button
          class="icon-btn"
          title="Назад"
          aria-label="Назад"
          disabled={!store.canGoBack}
          onclick={() => store.goBack()}
        >
          ‹
        </button>
        <button
          class="icon-btn"
          title="Вперёд"
          aria-label="Вперёд"
          disabled={!store.canGoForward}
          onclick={() => store.goForward()}
        >
          ›
        </button>
        <button
          class="icon-btn"
          title="Главная"
          aria-label="Главная"
          onclick={() => store.navigate("home")}
        >
          ⌂
        </button>
      </div>
    </div>

    <form class="search-bar" onsubmit={handleSearchSubmit}>
      <span class="search-icon" aria-hidden="true">⌕</span>
      <input
        bind:this={searchInputEl}
        bind:value={store.searchQuery}
        type="text"
        placeholder="Что хочешь послушать?"
        aria-label="Поиск треков, исполнителей и плейлистов"
      />
      <kbd class="kbd-hint">Ctrl K</kbd>
    </form>

    <div class="titlebar-right">
      <button
        class="icon-btn"
        title="Очередь"
        aria-label="Очередь воспроизведения"
        class:active={store.queueOpen}
        onclick={() => (store.queueOpen = !store.queueOpen)}
      >
        ☰
      </button>
      <button class="icon-btn" title="Свернуть" aria-label="Свернуть" onclick={minimizeWindow}>
        ─
      </button>
      <button class="icon-btn" title="Развернуть" aria-label="Развернуть" onclick={toggleMaximize}>
        □
      </button>
      <button
        class="icon-btn close-btn"
        title={store.settings.minimizeToTray ? "Скрыть в трей" : "Закрыть"}
        aria-label="Закрыть"
        onclick={closeToTray}
      >
        ✕
      </button>
    </div>
  </header>

  <div class="workspace">
    <aside class="sidebar">
      <nav class="nav-group" aria-label="Основная навигация">
        <button
          class="nav-item"
          class:active={store.route === "home"}
          onclick={() => store.navigate("home")}
        >
          <span class="nav-icon">⌂</span>
          {#if !sidebarCollapsed}<span>Главная</span>{/if}
        </button>

        <button
          class="nav-item"
          class:active={store.route === "search"}
          onclick={() => store.navigate("search")}
        >
          <span class="nav-icon">⌕</span>
          {#if !sidebarCollapsed}<span>Поиск</span>{/if}
        </button>

        <button
          class="nav-item"
          class:active={store.route === "library"}
          onclick={() => store.navigate("library")}
        >
          <span class="nav-icon">▤</span>
          {#if !sidebarCollapsed}<span>Библиотека</span>{/if}
        </button>
      </nav>

      {#if !sidebarCollapsed}
        <div class="sidebar-section-label">БЫСТРЫЙ ДОСТУП</div>
      {/if}

      <nav class="nav-group" aria-label="Быстрый доступ">
        <button
          class="nav-item"
          class:active={store.route === "history"}
          onclick={() => store.navigate("history")}
        >
          <span class="nav-icon">◷</span>
          {#if !sidebarCollapsed}<span>История</span>{/if}
        </button>

        <button
          class="nav-item"
          class:active={store.route === "likes"}
          onclick={() => store.navigate("likes")}
        >
          <span class="nav-icon">♡</span>
          {#if !sidebarCollapsed}<span>Любимые треки</span>{/if}
        </button>
      </nav>

      <div class="sidebar-spacer"></div>

      <div class="sidebar-footer">
        <button
          class="nav-item"
          onclick={() => (sidebarCollapsed = !sidebarCollapsed)}
          title={sidebarCollapsed ? "Развернуть панель" : "Свернуть панель"}
        >
          <span class="nav-icon">{sidebarCollapsed ? "»" : "«"}</span>
          {#if !sidebarCollapsed}<span>Свернуть</span>{/if}
        </button>

        <button
          class="nav-item"
          class:active={store.route === "settings"}
          onclick={() => store.navigate("settings")}
        >
          <span class="nav-icon">⚙</span>
          {#if !sidebarCollapsed}<span>Настройки</span>{/if}
        </button>

        <button
          class="account-btn"
          class:active={store.route === "profile"}
          onclick={() => {
            if (store.auth.isAuthenticated) {
              store.navigate("profile");
            } else {
              store.authModalOpen = true;
            }
          }}
        >
          <span class="avatar-dot">{store.auth.isAuthenticated ? "U" : "?"}</span>
          {#if !sidebarCollapsed}
            <span class="account-label">
              {store.auth.isAuthenticated ? store.auth.username : "Войти в аккаунт"}
            </span>
          {/if}
        </button>
      </div>
    </aside>

    <main class="content">
      {#if store.route === "home"}
        <HomePage />
      {:else if store.route === "search"}
        <SearchPage />
      {:else if store.route === "library"}
        <LibraryPage initialTab="likes" />
      {:else if store.route === "history"}
        <LibraryPage initialTab="recent" />
      {:else if store.route === "likes"}
        <LibraryPage initialTab="likes" />
      {:else if store.route === "profile"}
        <ProfilePage />
      {:else if store.route === "settings"}
        <SettingsPage />
      {/if}
    </main>

    {#if store.queueOpen}
      <QueueDrawer />
    {/if}
  </div>

  <PlayerBar />
</div>

<AuthModal />

<style>
  .shell {
    display: grid;
    grid-template-rows: var(--titlebar-height) 1fr var(--player-height);
    height: 100vh;
    width: 100vw;
    background: var(--bg-root);
  }

  .titlebar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 0 10px 0 14px;
    background: var(--bg-sidebar);
    border-bottom: 1px solid var(--border-subtle);
  }

  .titlebar-left {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    font-weight: 700;
    font-size: 14px;
  }

  .brand-badge {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    background: var(--accent);
    color: #fff;
  }

  .nav-history {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .icon-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 28px;
    height: 28px;
    border-radius: var(--radius-sm);
    color: var(--text-secondary);
  }

  .icon-btn:hover:not(:disabled),
  .icon-btn.active {
    background: var(--bg-surface-hover);
    color: var(--text-primary);
  }

  .icon-btn:disabled {
    opacity: 0.35;
    cursor: default;
  }

  .close-btn:hover {
    background: #c53030;
    color: #fff;
  }

  .search-bar {
    flex: 1;
    max-width: 440px;
    display: flex;
    align-items: center;
    gap: 8px;
    height: 30px;
    padding: 0 10px;
    border-radius: var(--radius-pill);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
  }

  .search-bar input {
    flex: 1;
    background: transparent;
    border: none;
    outline: none;
    font-size: 13px;
  }

  .search-icon {
    color: var(--text-muted);
    font-size: 14px;
  }

  .kbd-hint {
    font-size: 11px;
    color: var(--text-muted);
    background: var(--bg-root);
    padding: 2px 6px;
    border-radius: 4px;
    border: 1px solid var(--border-subtle);
  }

  .titlebar-right {
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .workspace {
    display: flex;
    min-height: 0;
    overflow: hidden;
  }

  .sidebar {
    width: var(--sidebar-width);
    flex-shrink: 0;
    display: flex;
    flex-direction: column;
    padding: 10px 8px;
    background: var(--bg-sidebar);
    border-right: 1px solid var(--border-subtle);
  }

  .sidebar-collapsed .sidebar {
    width: 60px;
  }

  .nav-group {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .sidebar-section-label {
    margin: 14px 10px 6px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 10px;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    border: 1px solid transparent;
    text-align: left;
  }

  .nav-item:hover {
    background: var(--bg-surface);
    color: var(--text-primary);
  }

  .nav-item.active {
    background: var(--bg-surface);
    color: var(--text-primary);
    border-color: var(--border-accent);
  }

  .nav-icon {
    width: 18px;
    text-align: center;
    flex-shrink: 0;
  }

  .sidebar-spacer {
    flex: 1;
  }

  .sidebar-footer {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding-top: 8px;
    border-top: 1px solid var(--border-subtle);
  }

  .account-btn {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 38px;
    padding: 0 8px;
    margin-top: 4px;
    border-radius: var(--radius-md);
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    color: var(--text-primary);
  }

  .account-btn:hover,
  .account-btn.active {
    border-color: var(--border-accent);
  }

  .avatar-dot {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: var(--accent-soft);
    color: var(--accent);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-weight: 700;
    font-size: 12px;
    flex-shrink: 0;
  }

  .account-label {
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 20px 24px;
    background: radial-gradient(circle at 12% 0%, rgba(255, 85, 0, 0.08), transparent 45%),
      var(--bg-root);
  }
</style>
