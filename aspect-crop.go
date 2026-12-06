// Command aspectcrop prints the 16:9 center crop for common video sizes.
// Standalone: the app never builds or runs this file.
package main

import (
	"fmt"
	"math"
	"os"
)

type crop struct {
	x, y, width, height int
}

func centerCrop(videoWidth, videoHeight int) crop {
	width := videoWidth
	height := int(math.Round(float64(videoWidth) * 9 / 16))

	if height > videoHeight {
		height = videoHeight
		width = int(math.Round(float64(videoHeight) * 16 / 9))
	}

	return crop{
		x:      int(math.Round(float64(videoWidth-width) / 2)),
		y:      int(math.Round(float64(videoHeight-height) / 2)),
		width:  width,
		height: height,
	}
}

func main() {
	cases := []struct {
		source [2]int
		want   crop
	}{
		{[2]int{1920, 1080}, crop{0, 0, 1920, 1080}},
		{[2]int{1280, 720}, crop{0, 0, 1280, 720}},
		{[2]int{640, 480}, crop{0, 60, 640, 360}},
		{[2]int{1080, 1920}, crop{0, 656, 1080, 608}},
	}

	failed := 0
	for _, test := range cases {
		got := centerCrop(test.source[0], test.source[1])
		status := "ok"
		if got != test.want {
			status = "FAIL"
			failed++
		}
		fmt.Printf(
			"%dx%d -> x=%d y=%d w=%d h=%d %s\n",
			test.source[0], test.source[1],
			got.x, got.y, got.width, got.height,
			status,
		)
	}

	if failed > 0 {
		os.Exit(1)
	}
}
