package handlers

import (
	"strings"

	"github.com/gofiber/fiber/v2"
)

// Actor represents an ActivityPub actor
type Actor struct {
	Context           []string  `json:"@context"`
	ID                string    `json:"id"`
	Type              string    `json:"type"`
	PreferredUsername string    `json:"preferredUsername"`
	Name              string    `json:"name"`
	Summary           string    `json:"summary"`
	Inbox             string    `json:"inbox"`
	Outbox            string    `json:"outbox"`
	Followers         string    `json:"followers"`
	Following         string    `json:"following"`
	PublicKey         PublicKey `json:"publicKey"`
}

// PublicKey represents the actor's public key
type PublicKey struct {
	ID           string `json:"id"`
	Owner        string `json:"owner"`
	PublicKeyPem string `json:"publicKeyPem"`
}

// GetActor handles GET /users/:username
func GetActor(c *fiber.Ctx) error {
	username := c.Params("username")
	baseURL := "https://example.com"
	actorID := baseURL + "/users/" + username

	accept := c.Get("Accept", "application/activity+json")

	actor := Actor{
		Context: []string{
			"https://www.w3.org/ns/activitystreams",
			"https://w3id.org/security/v1",
		},
		ID:                actorID,
		Type:              "Person",
		PreferredUsername: username,
		Name:              "User " + username,
		Summary:           "A sample XQ user",
		Inbox:             actorID + "/inbox",
		Outbox:            actorID + "/outbox",
		Followers:         actorID + "/followers",
		Following:         actorID + "/following",
		PublicKey: PublicKey{
			ID:           actorID + "#main-key",
			Owner:        actorID,
			PublicKeyPem: "-----BEGIN PUBLIC KEY-----\n...\n-----END PUBLIC KEY-----",
		},
	}

	if strings.Contains(accept, "application/x-xq") {
		// Return Protocol Buffer format
		c.Set("Content-Type", "application/x-xq")
		// In real implementation, encode to protobuf
		return c.SendString("Binary protobuf data would be here")
	}

	c.Set("Content-Type", "application/activity+json")
	return c.JSON(actor)
}
