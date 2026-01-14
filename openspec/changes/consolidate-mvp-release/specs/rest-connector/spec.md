# REST API Data Source Connector

## ADDED Requirements

### Requirement: REST Connector Configuration

The system SHALL provide a RESTConnectorConfig component for configuring REST API data sources.

#### Scenario: Configure basic REST endpoint
- **WHEN** an administrator selects "REST API" as the data source type
- **AND** enters the base URL "https://api.example.com/v1"
- **THEN** the system validates the URL format
- **AND** enables authentication configuration

#### Scenario: Configure request headers
- **WHEN** an administrator adds custom headers like "X-API-Version: 2"
- **THEN** the headers are saved and sent with each request

#### Scenario: Configure request parameters
- **WHEN** an administrator adds query parameters for pagination
- **THEN** the system includes these parameters in API calls

### Requirement: REST Authentication

The system SHALL support multiple authentication methods for REST API data sources.

#### Scenario: Configure Basic Authentication
- **WHEN** an administrator selects "Basic Auth" and enters username/password
- **THEN** the credentials are securely stored
- **AND** requests include the Authorization header

#### Scenario: Configure API Key Authentication
- **WHEN** an administrator selects "API Key" and enters the key
- **AND** specifies the header name as "X-API-Key"
- **THEN** requests include the API key in the specified header

#### Scenario: Configure OAuth2 Authentication
- **WHEN** an administrator enters client ID, client secret, and token URL
- **THEN** the system can obtain and refresh access tokens automatically

### Requirement: REST Response Mapping

The system SHALL provide response mapping capabilities for REST API data.

#### Scenario: Map JSON response to table
- **WHEN** an API returns JSON data with nested structure
- **AND** the administrator specifies the data path as "data.items"
- **THEN** the system extracts records from that path
- **AND** flattens nested objects into columns

#### Scenario: Configure field mappings
- **WHEN** an API response has field names like "user_id"
- **AND** the administrator creates a mapping to "userId"
- **THEN** the mapped field name is used in datasets

#### Scenario: Handle pagination
- **WHEN** an API uses cursor-based pagination
- **AND** the administrator configures the pagination settings
- **THEN** the system automatically fetches all pages of data

### Requirement: REST Connection Testing

The system SHALL provide connection testing capabilities for REST data sources.

#### Scenario: Test successful connection
- **WHEN** an administrator clicks "Test Connection"
- **THEN** the system makes a test request to the API
- **AND** displays "Connection successful" with response preview

#### Scenario: Test failed connection
- **WHEN** the REST data source is misconfigured
- **AND** the administrator clicks "Test Connection"
- **THEN** the system displays the error message
- **AND** suggests potential fixes

#### Scenario: Test with sample query
- **WHEN** the administrator runs a sample query
- **THEN** the system displays the first 10 records
- **AND** shows the inferred schema

### Requirement: REST Rate Limiting

The system SHALL handle API rate limiting gracefully.

#### Scenario: Configure rate limits
- **WHEN** an administrator configures a rate limit of 100 requests per minute
- **THEN** the system throttles requests accordingly

#### Scenario: Handle rate limit errors
- **WHEN** the system receives a 429 Too Many Requests response
- **AND** the response includes a Retry-After header
- **THEN** the system waits and retries the request
- **AND** logs the rate limit event
