package handlers

import (
	"strings"

	"github.com/gofiber/fiber/v2"
)

// OutboxCollection represents an ActivityPub OrderedCollection
type OutboxCollection struct {
	Context      string        `json:"@context"`
	ID           string        `json:"id"`
	Type         string        `json:"type"`
	TotalItems   int           `json:"totalItems"`
	OrderedItems []interface{} `json:"orderedItems"`
}

// GetOutbox handles GET /users/:username/outbox
func GetOutbox(c *fiber.Ctx) error {
	username := c.Params("username")
	baseURL := "https://example.com"
	actorID := baseURL + "/users/" + username

	accept := c.Get("Accept", "application/activity+json")

	collection := OutboxCollection{
		Context:    "https://www.w3.org/ns/activitystreams",
		ID:         actorID + "/outbox",
		Type:       "OrderedCollection",
		TotalItems: 1,
		OrderedItems: []interface{}{
			fiber.Map{
				"@context": "https://www.w3.org/ns/activitystreams",
				"id":       actorID + "/activities/1",
				"type":     "Create",
				"actor":    actorID,
				"object": fiber.Map{
					"id":           actorID + "/notes/1",
					"type":         "Note",
					"content":      "<p>Hello from XQ!</p>",
					"attributedTo": actorID,
				},
				"to": []string{"https://www.w3.org/ns/activitystreams#Public"},
			},
		},
	}

	if strings.Contains(accept, "application/x-xq") {
		// Return Protocol Buffer format
		c.Set("Content-Type", "application/x-xq")
		return c.SendString("Binary protobuf data would be here")
	}

	c.Set("Content-Type", "application/activity+json")
	return c.JSON(collection)
}
