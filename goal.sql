-- Example Postgres schema for rocket-factory testing

-- Extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Enum types
CREATE TYPE user_role AS ENUM ('owner', 'admin', 'member', 'viewer');
CREATE TYPE project_status AS ENUM ('draft', 'active', 'archived');
CREATE TYPE task_status AS ENUM ('todo', 'in_progress', 'done', 'blocked');

-- Core tables

CREATE TABLE orgs (
                      id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                      slug            text NOT NULL UNIQUE,
                      name            text NOT NULL,
                      metadata        jsonb NOT NULL DEFAULT '{}'::jsonb,
                      created_at      timestamptz NOT NULL DEFAULT now(),
                      updated_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE users (
                       id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                       email           citext NOT NULL UNIQUE,
                       display_name    text NOT NULL,
                       role            user_role NOT NULL DEFAULT 'member',
                       org_id          uuid NOT NULL,
                       profile         jsonb NOT NULL DEFAULT '{}'::jsonb,
                       is_active       boolean NOT NULL DEFAULT true,
                       created_at      timestamptz NOT NULL DEFAULT now(),
                       updated_at      timestamptz NOT NULL DEFAULT now(),
                       CONSTRAINT fk_users_org
                           FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE
);

CREATE INDEX idx_users_org_id ON users(org_id);
CREATE INDEX idx_users_role ON users(role);

CREATE TABLE projects (
                          id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                          org_id          uuid NOT NULL,
                          name            text NOT NULL,
                          slug            text NOT NULL,
                          status          project_status NOT NULL DEFAULT 'draft',
                          settings        jsonb NOT NULL DEFAULT '{}'::jsonb,
                          created_at      timestamptz NOT NULL DEFAULT now(),
                          updated_at      timestamptz NOT NULL DEFAULT now(),
                          CONSTRAINT uq_projects_org_slug UNIQUE (org_id, slug),
                          CONSTRAINT fk_projects_org
                              FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE
);

CREATE INDEX idx_projects_org_id ON projects(org_id);
CREATE INDEX idx_projects_status ON projects(status);

-- Many to many between users and projects
CREATE TABLE project_memberships (
                                     id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                                     project_id      uuid NOT NULL,
                                     user_id         uuid NOT NULL,
                                     role            user_role NOT NULL DEFAULT 'member',
                                     created_at      timestamptz NOT NULL DEFAULT now(),
                                     UNIQUE (project_id, user_id),
                                     CONSTRAINT fk_memberships_project
                                         FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
                                     CONSTRAINT fk_memberships_user
                                         FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX idx_memberships_project_id ON project_memberships(project_id);
CREATE INDEX idx_memberships_user_id ON project_memberships(user_id);

-- Task tables

CREATE TABLE tasks (
                       id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                       project_id      uuid NOT NULL,
                       title           text NOT NULL,
                       description     text,
                       status          task_status NOT NULL DEFAULT 'todo',
                       assignee_id     uuid,
                       priority        int NOT NULL DEFAULT 0,
                       due_date        date,
                       labels          text[] NOT NULL DEFAULT '{}',
                       extra_data      jsonb NOT NULL DEFAULT '{}'::jsonb,
                       created_at      timestamptz NOT NULL DEFAULT now(),
                       updated_at      timestamptz NOT NULL DEFAULT now(),
                       CONSTRAINT fk_tasks_project
                           FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
                       CONSTRAINT fk_tasks_assignee
                           FOREIGN KEY (assignee_id) REFERENCES users(id) ON DELETE SET NULL,
                       CONSTRAINT chk_priority_non_negative
                           CHECK (priority >= 0)
);

CREATE INDEX idx_tasks_project_id ON tasks(project_id);
CREATE INDEX idx_tasks_assignee_id ON tasks(assignee_id);
CREATE INDEX idx_tasks_status ON tasks(status);

CREATE TABLE task_comments (
                               id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                               task_id         uuid NOT NULL,
                               author_id       uuid NOT NULL,
                               body            text NOT NULL,
                               created_at      timestamptz NOT NULL DEFAULT now(),
                               updated_at      timestamptz NOT NULL DEFAULT now(),
                               CONSTRAINT fk_comments_task
                                   FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
                               CONSTRAINT fk_comments_author
                                   FOREIGN KEY (author_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX idx_task_comments_task_id ON task_comments(task_id);

-- API keys and sessions

CREATE TABLE api_keys (
                          id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                          org_id          uuid NOT NULL,
                          name            text NOT NULL,
                          token_hash      text NOT NULL,
                          scopes          text[] NOT NULL DEFAULT '{}',
                          last_used_at    timestamptz,
                          expires_at      timestamptz,
                          created_at      timestamptz NOT NULL DEFAULT now(),
                          CONSTRAINT uq_api_keys_org_name UNIQUE (org_id, name),
                          CONSTRAINT fk_api_keys_org
                              FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE
);

CREATE INDEX idx_api_keys_org_id ON api_keys(org_id);
CREATE INDEX idx_api_keys_expires_at ON api_keys(expires_at);

CREATE TABLE sessions (
                          id              uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
                          user_id         uuid NOT NULL,
                          org_id          uuid NOT NULL,
                          session_token   text NOT NULL UNIQUE,
                          user_agent      text,
                          ip_address      inet,
                          expires_at      timestamptz NOT NULL,
                          created_at      timestamptz NOT NULL DEFAULT now(),
                          CONSTRAINT fk_sessions_user
                              FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                          CONSTRAINT fk_sessions_org
                              FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE
);

CREATE INDEX idx_sessions_user_id ON sessions(user_id);
CREATE INDEX idx_sessions_org_id ON sessions(org_id);
CREATE INDEX idx_sessions_expires_at ON sessions(expires_at);

-- Audit log

CREATE TABLE audit_log (
                           id              bigserial PRIMARY KEY,
                           org_id          uuid NOT NULL,
                           actor_user_id   uuid,
                           actor_api_key_id uuid,
                           action          text NOT NULL,
                           resource_type   text NOT NULL,
                           resource_id     uuid,
                           metadata        jsonb NOT NULL DEFAULT '{}'::jsonb,
                           created_at      timestamptz NOT NULL DEFAULT now(),
                           CONSTRAINT fk_audit_org
                               FOREIGN KEY (org_id) REFERENCES orgs(id) ON DELETE CASCADE,
                           CONSTRAINT fk_audit_actor_user
                               FOREIGN KEY (actor_user_id) REFERENCES users(id) ON DELETE SET NULL,
                           CONSTRAINT fk_audit_actor_api_key
                               FOREIGN KEY (actor_api_key_id) REFERENCES api_keys(id) ON DELETE SET NULL
);

CREATE INDEX idx_audit_org_id ON audit_log(org_id);
CREATE INDEX idx_audit_created_at ON audit_log(created_at);
CREATE INDEX idx_audit_resource ON audit_log(resource_type, resource_id);
