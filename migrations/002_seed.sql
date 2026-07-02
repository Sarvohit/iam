-- 002_seed.sql
-- Seeds the default permissions into the permissions table.
-- These are all the actions that can be controlled in the system.
-- ON CONFLICT DO NOTHING = safe to run multiple times without errors.

INSERT INTO permissions (name, description) VALUES
    ('user:create',         'Create new users'),
    ('user:read',           'View user profiles'),
    ('user:update',         'Update user details'),
    ('user:delete',         'Delete users'),
    ('organization:read',   'View organization details'),
    ('organization:update', 'Update organization settings'),
    ('role:create',         'Create new roles'),
    ('role:update',         'Update roles'),
    ('role:delete',         'Delete roles'),
    ('permission:assign',   'Assign permissions to roles'),
    ('member:add',          'Add members to organization'),
    ('member:remove',       'Remove members from organization'),
    ('api_key:create',      'Create API keys'),
    ('api_key:delete',      'Delete API keys'),
    ('audit_log:read',      'View audit logs')
ON CONFLICT (name) DO NOTHING;
