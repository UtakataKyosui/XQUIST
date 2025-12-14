package handlers

import (
	"strings"

	"github.com/gofiber/fiber/v2"
)

// WebFingerResponse represents the WebFinger response
type WebFingerResponse struct {
	Subject string           `json:"subject"`
	Aliases []string         `json:"aliases"`
	Links   []WebFingerLink  `json:"links"`
}

// WebFingerLink represents a link in WebFinger response
type WebFingerLink struct {
	Rel  string `json:"rel"`
	Type string `json:"type,omitempty"`
	Href string `json:"href,omitempty"`
}

// WebFinger handles GET /.well-known/webfinger
func WebFinger(c *fiber.Ctx) error {
	resource := c.Query("resource")
	if resource == "" {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": "Missing resource parameter",
		})
	}

	// Parse acct:user@domain format
	cleanResource := strings.TrimPrefix(resource, "acct:")
	parts := strings.Split(cleanResource, "@")

	if len(parts) != 2 {
		return c.Status(fiber.StatusBadRequest).JSON(fiber.Map{
			"error": "Invalid resource format",
		})
	}

	username := parts[0]
	domain := parts[1]
	actorURL := "https://" + domain + "/users/" + username

	return c.JSON(WebFingerResponse{
		Subject: "acct:" + username + "@" + domain,
		Aliases: []string{actorURL},
		Links: []WebFingerLink{
			{
				Rel:  "self",
				Type: "application/activity+json",
				Href: actorURL,
			},
			{
				Rel:  "self",
				Type: "application/x-xq",
				Href: actorURL,
			},
		},
	})
}
