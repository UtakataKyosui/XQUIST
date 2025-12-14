package dev.xq.handlers

import io.ktor.server.application.*
import io.ktor.server.response.*
import kotlinx.serialization.Serializable

@Serializable
data class HealthResponse(
    val status: String,
    val version: String
)

suspend fun healthCheck(call: ApplicationCall) {
    call.respond(HealthResponse(
        status = "ok",
        version = "0.1.0"
    ))
}
