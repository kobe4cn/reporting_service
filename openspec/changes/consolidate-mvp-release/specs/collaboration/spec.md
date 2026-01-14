# Collaboration Frontend Components

## ADDED Requirements

### Requirement: Share Dialog Component

The system SHALL provide a ShareDialog component that allows users to share dashboards, reports, and datasets with other users.

#### Scenario: Share dashboard with specific user
- **WHEN** a user clicks the "Share" button on a dashboard and searches for another user
- **AND** selects "View" permission level
- **THEN** the system creates a share record and sends a notification to the recipient

#### Scenario: Generate public share link
- **WHEN** a user enables "Public link" toggle in the ShareDialog
- **AND** sets an expiration date
- **THEN** the system generates a unique share URL that can be copied

### Requirement: Comment Panel Component

The system SHALL provide a CommentPanel component that enables threaded discussions on resources.

#### Scenario: Add comment to dashboard
- **WHEN** a user opens the comment panel and types a comment
- **AND** submits the comment
- **THEN** the comment appears in the thread with timestamp and author

#### Scenario: Reply to existing comment
- **WHEN** a user clicks "Reply" on a comment and submits a response
- **THEN** the reply appears nested under the original comment

#### Scenario: Mention user in comment
- **WHEN** a user types "@" followed by a username in a comment
- **THEN** an autocomplete dropdown shows matching users
- **AND** selecting a user creates a mention and sends a notification

### Requirement: Notification Center Component

The system SHALL provide a NotificationCenter component that displays real-time notifications.

#### Scenario: Receive share notification
- **WHEN** another user shares a resource with the current user
- **THEN** a notification appears in the NotificationCenter
- **AND** the unread count badge updates

#### Scenario: Mark notification as read
- **WHEN** the user clicks on a notification
- **THEN** the notification is marked as read
- **AND** the user is navigated to the related resource

#### Scenario: Mark all notifications as read
- **WHEN** the user clicks "Mark all as read"
- **THEN** all notifications are marked as read
- **AND** the unread count becomes zero

### Requirement: Alert Configuration Dialog

The system SHALL provide an AlertConfigDialog component for creating data-driven alerts.

#### Scenario: Create threshold alert
- **WHEN** a user configures an alert with condition "value > 1000"
- **AND** sets notification frequency to "Once per day"
- **THEN** the system creates an alert rule that triggers when the condition is met

#### Scenario: Test alert configuration
- **WHEN** a user clicks "Test Alert"
- **THEN** the system sends a test notification to verify the configuration

### Requirement: WebSocket Real-time Updates

The system SHALL provide real-time collaboration updates via WebSocket connection.

#### Scenario: Receive real-time comment notification
- **WHEN** another user adds a comment to the same dashboard
- **THEN** the first user receives the comment in real-time without page refresh

#### Scenario: Reconnect after connection loss
- **WHEN** the network connection is restored after a loss
- **THEN** the system automatically reconnects
- **AND** fetches any missed notifications
