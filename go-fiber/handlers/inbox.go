package handlers

import (
	"log"
	"strings"

	"github.com/gofiber/fiber/v2"
)

// Inbox handles POST /users/:username/inbox
func Inbox(c *fiber.Ctx) error {
	username := c.Params("username")
	contentType := c.Get("Content-Type", "")

	log.Printf("Received activity for %s (content-type: %s)", username, contentType)

	if strings.Contains(contentType, "application/x-xq") {
		// Parse XQ Protocol Buffer
		body := c.Body()
		log.Printf("XQ binary data received: %d bytes", len(body))

		// In real implementation:
		// 1. Decode protobuf
		// 2. Verify HTTP Signature
		// 3. Process activity based on type

		return c.SendStatus(fiber.StatusAccepted)
	}

	// For JSON-LD/ActivityPub format
	var activity map[string]interface{}
	if err := c.BodyParser(&activity); err != nil {
		log.Printf("Failed to parse activity: %v", err)
		return c.SendStatus(fiber.StatusBadRequest)
	}

	activityType, _ := activity["type"].(string)
	actor, _ := activity["actor"].(string)
	log.Printf("JSON-LD Activity received: %s from %s", activityType, actor)

	switch activityType {
	case "Follow":
		log.Printf("Follow request from %s", actor)
	case "Create":
		log.Printf("Create activity from %s", actor)
	case "Like":
		log.Printf("Like from %s", actor)
	case "Announce":
		log.Printf("Boost from %s", actor)
	default:
		log.Printf("Unhandled activity type: %s", activityType)
	}

	return c.SendStatus(fiber.StatusAccepted)
}
