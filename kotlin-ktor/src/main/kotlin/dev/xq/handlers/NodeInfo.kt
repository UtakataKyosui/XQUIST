package dev.xq.handlers

import io.ktor.server.application.*
import io.ktor.server.response.*
import kotlinx.serialization.Serializable

@Serializable
data class Software(
    val name: String,
    val version: String
)

@Serializable
data class NodeInfoResponse(
    val version: String,
    val software: Software,
    val protocols: List<String>,
    val openRegistrations: Boolean
)

suspend fun nodeInfo(call: ApplicationCall) {
    call.respond(NodeInfoResponse(
        version = "2.1",
        software = Software(
            name = "xq-ktor",
            version = "0.1.0"
        ),
        protocols = listOf("xq", "activitypub"),
        openRegistrations = false
    ))
}
