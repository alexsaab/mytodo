# TaskControl

> Современный сервис управления задачами с напоминаниями, группами, тегами и вложениями.  
> Modern task management service with reminders, groups, tags, and file attachments.

## 🚀 Технологии / Tech Stack

| Слой | Технология |
|---|---|
| Backend | Rust, Actix-Web 4, SQLx |
| Real-time | WebSocket (actix-ws) |
| Database | PostgreSQL 16 |
| Cache | Redis 7 |
| Auth | JWT (access + refresh tokens) |
| Email | lettre (SMTP) |
| Frontend | Vue 3, Vite, Pinia, Vue Router |
| CSS | Tailwind CSS 4 |
| i18n | 🇷🇺 Русский, 🇬🇧 English, 🇩🇪 Deutsch |
| Deploy | Docker Compose |

## ✨ Возможности / Features

- ✅ Создание и управление задачами с подзадачами
- 🏷️ Группы (списки) и теги для организации
- ⏰ Напоминания и будильники (уведомления, email, push)
- 📎 Вложения файлов (png, jpg, pdf, doc, xlsx и др.)
- 🔐 Регистрация и авторизация по email
- 📧 Email-уведомления
- 🌐 Мультиязычность (RU / EN / DE)
- 🌙 Тёмная тема
- 📱 Мобильный адаптивный дизайн (готов к Tauri 2)
- ⚡ Real-time обновления через WebSocket

## 🏗️ Быстрый старт / Quick Start

### Через Docker Compose (рекомендуется)

```bash
# Клонировать репозиторий
git clone https://github.com/alexsaab/taskcontrol.git
cd taskcontrol

# Запустить все сервисы
docker compose up -d

# Приложение доступно на:
# Frontend: http://localhost:5173
# Backend API: http://localhost:8080
# Mailpit (dev email): http://localhost:8025
```

### Локальная разработка

**Требования:** Rust 1.77+, Node.js 20+, PostgreSQL 16, Redis 7

```bash
# Backend
cd backend
cp ../.env.example .env  # Настроить переменные
cargo run

# Frontend (в другом терминале)
cd frontend
npm install
npm run dev
```

## 📁 Структура проекта

```
taskcontrol/
├── backend/               # Rust (Actix-Web) backend
│   ├── src/
│   │   ├── api/           # HTTP handlers
│   │   ├── domain/        # Models & entities
│   │   └── infrastructure/# DB, auth, email, WebSocket
│   └── migrations/        # SQL migrations
├── frontend/              # Vue 3 + Vite frontend
│   └── src/
│       ├── views/         # Page components
│       ├── stores/        # Pinia stores
│       ├── api/           # Axios API client
│       └── i18n/          # Translations
└── docker-compose.yml
```

## 🔗 API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/api/auth/register` | Регистрация |
| POST | `/api/auth/login` | Авторизация |
| POST | `/api/auth/refresh` | Обновление токена |
| GET | `/api/tasks` | Список задач |
| POST | `/api/tasks` | Создать задачу |
| GET | `/api/tasks/:id` | Получить задачу |
| PUT | `/api/tasks/:id` | Обновить задачу |
| DELETE | `/api/tasks/:id` | Удалить задачу |
| POST | `/api/tasks/:id/subtasks` | Добавить подзадачу |
| POST | `/api/tasks/:id/reminders` | Добавить напоминание |
| POST | `/api/tasks/:id/files` | Загрузить файл |
| GET | `/api/groups` | Список групп |
| GET | `/api/tags` | Список тегов |
| GET | `/api/ws?token=...` | WebSocket подключение |

## 📄 Лицензия / License

MIT
