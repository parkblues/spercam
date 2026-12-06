// Command stampbounds prints the capture stamp box and scrim ellipse.
// Standalone: the app never builds or runs this file.
package main

import (
	"fmt"
	"math"
	"os"
)

const (
	fontSize  = 26.0
	lineGap   = 8.0
	margin    = 28.0
	scrimPadX = 56.0
	scrimPadY = 34.0
)

type stamp struct {
	x, y, width, height float64
	centerX, centerY    float64
	radiusX, radiusY    float64
}

func layout(canvasWidth, canvasHeight float64, lineWidths []float64) stamp {
	width := 0.0
	for _, value := range lineWidths {
		width = math.Max(width, value)
	}

	height := fontSize
	if len(lineWidths) > 1 {
		height = fontSize*2 + lineGap
	}

	x := margin
	y := canvasHeight - margin - height

	return stamp{
		x:       x,
		y:       y,
		width:   width,
		height:  height,
		centerX: x + width/2,
		centerY: y + height/2,
		radiusX: width/2 + scrimPadX,
		radiusY: height/2 + scrimPadY,
	}
}

func main() {
	const canvasWidth = 1280.0
	const canvasHeight = 720.0

	example := layout(canvasWidth, canvasHeight, []float64{196, 64})

	fmt.Printf("canvas %.0fx%.0f\n", canvasWidth, canvasHeight)
	fmt.Printf("text origin %.1f,%.1f\n", example.x, example.y)
	fmt.Printf("text box %.1fx%.1f\n", example.width, example.height)
	fmt.Printf("scrim center %.1f,%.1f\n", example.centerX, example.centerY)
	fmt.Printf("scrim radii %.1fx%.1f\n", example.radiusX, example.radiusY)

	inside := example.x+example.width <= canvasWidth-margin
	fmt.Println("fits inside margins:", inside)
	if !inside {
		os.Exit(1)
	}
}
