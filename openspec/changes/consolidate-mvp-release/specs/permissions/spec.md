# Permission Management UI

## ADDED Requirements

### Requirement: Role Management Interface

The system SHALL provide a RoleManagement component for administrators to create and manage roles.

#### Scenario: Create new role
- **WHEN** an administrator clicks "Create Role" and enters role name "Analyst"
- **AND** provides a description
- **THEN** the new role is created and appears in the role list

#### Scenario: Edit role name
- **WHEN** an administrator clicks "Edit" and changes the role name
- **THEN** the role name is updated across the system

#### Scenario: Delete role
- **WHEN** an administrator clicks "Delete" and confirms the action
- **THEN** the role is removed
- **AND** users assigned to that role have it revoked

### Requirement: Permission Matrix

The system SHALL provide a PermissionMatrix component for configuring role permissions.

#### Scenario: Grant resource permissions
- **WHEN** an administrator checks "Edit" permission for "Dashboards" resource type
- **THEN** users with that role can edit all dashboards they have access to

#### Scenario: Batch permission assignment
- **WHEN** an administrator selects multiple resource types and clicks "Grant All"
- **THEN** all selected permissions are enabled for the role

#### Scenario: View permission inheritance
- **WHEN** a role inherits permissions from a parent role
- **THEN** inherited permissions are shown with a visual indicator
- **AND** administrators can override inherited permissions

### Requirement: User Role Assignment

The system SHALL provide a UserRoleAssignment component for managing user roles.

#### Scenario: Assign role to user
- **WHEN** an administrator adds the "Analyst" role to a user
- **THEN** the user immediately gains the permissions of that role

#### Scenario: Bulk role assignment
- **WHEN** an administrator selects multiple users and clicks "Bulk Assign Role"
- **THEN** all selected users are assigned the chosen role

#### Scenario: Remove role from user
- **WHEN** an administrator removes one role from a user with multiple roles
- **THEN** the user loses the permissions specific to that role
- **AND** retains permissions from remaining roles

### Requirement: Resource Permission Configuration

The system SHALL provide a ResourcePermissionConfig component for fine-grained resource access control.

#### Scenario: Grant dashboard access to specific user
- **WHEN** an administrator adds a user with "View" permission to a dashboard
- **THEN** that user can view the dashboard
- **BUT** cannot edit or delete it

#### Scenario: Grant folder access
- **WHEN** an administrator grants "Edit" permission to a folder
- **AND** enables "Apply to children"
- **THEN** all resources within the folder inherit the permission
