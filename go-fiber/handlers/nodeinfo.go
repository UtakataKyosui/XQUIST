package handlers

import (
	"github.com/gofiber/fiber/v2"
)

// NodeInfoResponse represents NodeInfo 2.1 response
type NodeInfoResponse struct {
	Version           string   `json:"version"`
	Software          Software `json:"software"`
	Protocols         []string `json:"protocols"`
	OpenRegistrations bool     `json:"openRegistrations"`
}

// Software represents the software information
type Software struct {
	Name    string `json:"name"`
	Version string `json:"version"`
}

// NodeInfo handles GET /nodeinfo
func NodeInfo(c *fiber.Ctx) error {
	return c.JSON(NodeInfoResponse{
		Version: "2.1",
		Software: Software{
			Name:    "xq-fiber",
			Version: "0.1.0",
		},
		Protocols:         []string{"xq", "activitypub"},
		OpenRegistrations: false,
	})
}
