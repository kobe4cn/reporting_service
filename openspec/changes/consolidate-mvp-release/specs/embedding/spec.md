# Embedded SDK

## ADDED Requirements

### Requirement: SDK Core Package

The system SHALL provide an npm package @insightflow/embed for embedding dashboards in third-party applications.

#### Scenario: Install SDK via npm
- **WHEN** a developer runs "npm install @insightflow/embed"
- **THEN** the package is installed with TypeScript definitions

#### Scenario: Initialize SDK
- **WHEN** a developer calls `InsightFlow.init({ apiKey: 'xxx', baseUrl: 'https://bi.example.com' })`
- **THEN** the SDK is initialized and ready to embed dashboards

### Requirement: Dashboard Embedding

The system SHALL provide methods to embed dashboards in web applications.

#### Scenario: Embed dashboard in div
- **WHEN** a developer calls `InsightFlow.embedDashboard({ dashboardId: '123', container: '#dashboard-container' })`
- **THEN** the dashboard renders in the specified container

#### Scenario: Embed with custom dimensions
- **WHEN** a developer specifies `width: '100%'` and `height: '600px'`
- **THEN** the embedded dashboard uses those dimensions

#### Scenario: Embed in responsive mode
- **WHEN** a developer embeds a dashboard with `responsive: true`
- **AND** the container size changes
- **THEN** the dashboard automatically resizes to fit

### Requirement: Authentication Integration

The system SHALL support multiple authentication methods for embedded dashboards.

#### Scenario: Embed with JWT token
- **WHEN** a developer provides a user JWT token via `InsightFlow.embedDashboard({ token: userJwt, ... })`
- **THEN** the embedded dashboard uses the user's permissions

#### Scenario: Embed with anonymous access
- **WHEN** a dashboard is configured for public access
- **AND** a developer embeds it without authentication
- **THEN** the dashboard renders with read-only access

#### Scenario: Handle token refresh
- **WHEN** an embedded dashboard's token is about to expire
- **THEN** the SDK calls the configured `onTokenExpired` callback
- **AND** the developer can provide a new token

### Requirement: Filter Integration

The system SHALL allow external applications to control dashboard filters.

#### Scenario: Set filter programmatically
- **WHEN** a developer calls `dashboard.setFilter('region', 'North America')`
- **THEN** the dashboard updates to show filtered data

#### Scenario: Listen for filter changes
- **WHEN** a user changes a filter in the embedded dashboard
- **THEN** the `onFilterChange` callback receives the new filter values

#### Scenario: Sync filters with parent application
- **WHEN** a user selects a date range in the parent application
- **THEN** the embedded dashboard automatically applies the same filter

### Requirement: Event Communication

The system SHALL provide bi-directional event communication between embedded dashboards and host applications.

#### Scenario: Listen for widget click
- **WHEN** a user clicks on a chart data point
- **THEN** the `onWidgetClick` callback receives the clicked data details

#### Scenario: Navigate from embedded dashboard
- **WHEN** a user clicks to drill down
- **THEN** the `onNavigate` callback is called
- **AND** the host application can handle navigation

#### Scenario: Send custom events to dashboard
- **WHEN** a developer calls `dashboard.trigger('refresh')`
- **THEN** the dashboard refreshes its data

### Requirement: Theming Support

The system SHALL support theming for embedded dashboards.

#### Scenario: Use custom theme
- **WHEN** a developer provides a theme configuration with custom colors
- **THEN** the embedded dashboard uses those colors

#### Scenario: Match host application theme
- **WHEN** a developer sets `theme: 'dark'`
- **THEN** the embedded dashboard uses dark mode styling

#### Scenario: Override specific styles
- **WHEN** a developer provides CSS custom properties
- **THEN** the embedded dashboard applies those overrides

### Requirement: SDK Documentation and Examples

The system SHALL provide comprehensive documentation and examples for the SDK.

#### Scenario: View API reference
- **WHEN** a developer browses the API reference documentation
- **THEN** they see all available methods with TypeScript signatures

#### Scenario: Run example project
- **WHEN** a developer clones the example repository and runs "npm install && npm start"
- **THEN** a working example with embedded dashboards runs locally

#### Scenario: View framework-specific guides
- **WHEN** a developer views the React integration guide
- **THEN** they see examples using React hooks and components
