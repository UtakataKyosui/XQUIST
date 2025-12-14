/**
 * XQ Protocol - Ktor Implementation
 *
 * A sample implementation of the XQ protocol using Kotlin Ktor.
 */
package dev.xq

import dev.xq.handlers.*
import io.ktor.serialization.kotlinx.json.*
import io.ktor.server.application.*
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import io.ktor.server.plugins.callloging.*
import io.ktor.server.plugins.contentnegotiation.*
import io.ktor.server.plugins.cors.routing.*
import io.ktor.server.routing.*
import kotlinx.serialization.json.Json

fun main() {
    embeddedServer(Netty, port = 3000, host = "0.0.0.0") {
        configurePlugins()
        configureRouting()
    }.start(wait = true)
}

fun Application.configurePlugins() {
    install(ContentNegotiation) {
        json(Json {
            prettyPrint = true
            isLenient = true
        })
    }
    install(CORS) {
        anyHost()
    }
    install(CallLogging)
}

fun Application.configureRouting() {
    routing {
        get("/health") { healthCheck(call) }
        get("/nodeinfo") { nodeInfo(call) }
        get("/.well-known/webfinger") { webfinger(call) }
        get("/users/{username}") { getActor(call) }
        post("/users/{username}/inbox") { inbox(call) }
        get("/users/{username}/outbox") { getOutbox(call) }
    }
    
    println("🚀 XQ Ktor server running on http://0.0.0.0:3000")
}
