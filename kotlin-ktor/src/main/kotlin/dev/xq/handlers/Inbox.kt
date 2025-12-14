package dev.xq.handlers

import io.ktor.http.*
import io.ktor.server.application.*
import io.ktor.server.request.*
import io.ktor.server.response.*

suspend fun inbox(call: ApplicationCall) {
    val username = call.parameters["username"] ?: return
    val contentType = call.request.contentType().toString()
    
    println("Received activity for $username (content-type: $contentType)")
    
    if (contentType.contains("application/x-xq")) {
        // Parse XQ Protocol Buffer
        val body = call.receiveChannel().toByteArray().size
        println("XQ binary data received: $body bytes")
        
        // In real implementation:
        // 1. Decode protobuf
        // 2. Verify HTTP Signature
        // 3. Process activity based on type
        
        call.respond(HttpStatusCode.Accepted)
        return
    }
    
    // For JSON-LD/ActivityPub format
    try {
        val activity = call.receive<Map<String, Any>>()
        val activityType = activity["type"]
        val actor = activity["actor"]
        println("JSON-LD Activity received: $activityType from $actor")
        
        when (activityType) {
            "Follow" -> println("Follow request from $actor")
            "Create" -> println("Create activity from $actor")
            "Like" -> println("Like from $actor")
            "Announce" -> println("Boost from $actor")
            else -> println("Unhandled activity type: $activityType")
        }
        
        call.respond(HttpStatusCode.Accepted)
    } catch (e: Exception) {
        println("Failed to parse activity: ${e.message}")
        call.respond(HttpStatusCode.BadRequest)
    }
}

private suspend fun io.ktor.utils.io.ByteReadChannel.toByteArray(): ByteArray {
    val packets = mutableListOf<Byte>()
    while (!isClosedForRead) {
        val byte = readByte()
        packets.add(byte)
    }
    return packets.toByteArray()
}
