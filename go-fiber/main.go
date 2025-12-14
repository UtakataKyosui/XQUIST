// XQ Protocol - Fiber Implementation
//
// A sample implementation of the XQ protocol using Go Fiber.
package main

import (
	"log"

	"github.com/gofiber/fiber/v2"
	"github.com/gofiber/fiber/v2/middleware/cors"
	"github.com/gofiber/fiber/v2/middleware/logger"

	"github.com/xq-examples/go-fiber/handlers"
)

func main() {
	app := fiber.New(fiber.Config{
		AppName: "XQ Fiber v0.1.0",
	})

	// Middleware
	app.Use(logger.New())
	app.Use(cors.New())

	// Routes
	app.Get("/health", handlers.HealthCheck)
	app.Get("/nodeinfo", handlers.NodeInfo)
	app.Get("/.well-known/webfinger", handlers.WebFinger)
	app.Get("/users/:username", handlers.GetActor)
	app.Post("/users/:username/inbox", handlers.Inbox)
	app.Get("/users/:username/outbox", handlers.GetOutbox)

	log.Println("🚀 XQ Fiber server running on http://0.0.0.0:3000")
	log.Fatal(app.Listen(":3000"))
}
