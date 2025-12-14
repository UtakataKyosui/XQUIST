package dev.xq.handlers

import io.ktor.http.*
import io.ktor.server.application.*
import io.ktor.server.response.*
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.*

@Serializable
data class OutboxCollection(
    @SerialName("@context")
    val context: String,
    val id: String,
    val type: String,
    val totalItems: Int,
    val orderedItems: List<JsonElement>
)

suspend fun getOutbox(call: ApplicationCall) {
    val username = call.parameters["username"] ?: return
    val baseUrl = "https://example.com"
    val actorId = "$baseUrl/users/$username"
    
    val accept = call.request.headers["Accept"] ?: "application/activity+json"
    
    if (accept.contains("application/x-xq")) {
        // Return Protocol Buffer format
        call.response.header(HttpHeaders.ContentType, "application/x-xq")
        call.respondText("Binary protobuf data would be here")
        return
    }
    
    val activity = buildJsonObject {
        put("@context", "https://www.w3.org/ns/activitystreams")
        put("id", "$actorId/activities/1")
        put("type", "Create")
        put("actor", actorId)
        putJsonObject("object") {
            put("id", "$actorId/notes/1")
            put("type", "Note")
            put("content", "<p>Hello from XQ!</p>")
            put("attributedTo", actorId)
        }
        putJsonArray("to") {
            add("https://www.w3.org/ns/activitystreams#Public")
        }
    }
    
    call.response.header(HttpHeaders.ContentType, "application/activity+json")
    call.respond(OutboxCollection(
        context = "https://www.w3.org/ns/activitystreams",
        id = "$actorId/outbox",
        type = "OrderedCollection",
        totalItems = 1,
        orderedItems = listOf(activity)
    ))
}
