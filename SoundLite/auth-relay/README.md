# SoundLite Auth Relay (Cloudflare Workers)

Минимальный сервер авторизации, чтобы ваши друзья могли входить в **SoundLite** без своего `Client ID` и `Client Secret`. Секретный ключ хранится **только** в зашифрованных секретах Cloudflare и не попадает в `.exe`.

## Настройка за 3 минуты (через браузер Cloudflare)

1. Зайдите на [dash.cloudflare.com](https://dash.cloudflare.com) → **Workers & Pages** → **Create** → **Create Worker**.
2. Назовите его, например, `soundlite-auth-relay`, и нажмите **Deploy**.
3. Нажмите **Edit code**, замените содержимое на код из файла `worker.js` и нажмите **Deploy**.
4. Откройте **Settings → Variables and Secrets** и добавьте:
   - `SC_CLIENT_ID` — ваш Client ID (тип: *Secret* или *Text*).
   - `SC_CLIENT_SECRET` — ваш Client Secret (обязательно тип: **Secret**).
   - `SC_REDIRECT_URI` — `https://<ваш-воркер>.workers.dev/auth/callback`.
5. В настройках приложения на `https://soundcloud.com/you/apps` впишите **Redirect URI**:
   `https://<ваш-воркер>.workers.dev/auth/callback`.
6. Скопируйте адрес воркера (`https://<ваш-воркер>.workers.dev`) и вставьте его в SoundLite в окне входа во вкладке **Через сервер**.
