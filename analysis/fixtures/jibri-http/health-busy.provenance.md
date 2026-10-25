Source: reference/jibri/src/main/kotlin/org/jitsi/jibri/health/JibriHealth.kt (JibriHealth, EnvironmentContext),
        reference/jibri/src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt (JibriStatus, OverallHealth,
        ComponentHealthDetails, lines 22-49), reference/jibri/src/main/kotlin/org/jitsi/jibri/status/ComponentBusyStatus.kt,
        ComponentHealthStatus.kt, and reference/jibri/src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.kt
        (expectedStatus IDLE/HEALTHY lines 20-22; busy case with EnvironmentContext("meet.jit.si") lines 44-46)
Record: analysis/records/jibri/src/main/kotlin/org/jitsi/jibri/health/JibriHealth.md and
        analysis/records/jibri/src/test/kotlin/org/jitsi/jibri/api/http/HttpApiTest.md

Field names (busyStatus, health, healthStatus, details, environmentContext, name) are the
Kotlin val names serialized by Jackson (JsonAutoDetect fieldVisibility ANY, JsonInclude
NON_NULL on JibriHealth per JibriHealth.kt). Enum literals IDLE/BUSY/HEALTHY and the
environment name "meet.jit.si" are verbatim HttpApiTest values.
