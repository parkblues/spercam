// Command filenames prints a SPERCAM capture file name.
// Standalone: the app never builds or runs this file.
package main

import (
	"flag"
	"fmt"
	"regexp"
	"strings"
	"time"
)

var unsafe = regexp.MustCompile(`[\\/:*?"<>|\s]+`)

func safePic(name string) string {
	cleaned := unsafe.ReplaceAllString(strings.TrimSpace(name), "_")
	if cleaned == "" {
		return "PIC"
	}
	return cleaned
}

func fileName(at time.Time, pic string) string {
	return fmt.Sprintf(
		"%s_%s_%s.png",
		at.Format("150405"),
		at.Format("02012006"),
		safePic(pic),
	)
}

func main() {
	pic := flag.String("pic", "ADYA", "PIC label")
	at := flag.String("at", "", "capture time as 2006-01-02 15:04:05")
	flag.Parse()

	moment := time.Now()
	if *at != "" {
		parsed, err := time.Parse("2006-01-02 15:04:05", *at)
		if err != nil {
			fmt.Println("invalid -at value:", err)
			return
		}
		moment = parsed
	}

	fmt.Println(fileName(moment, *pic))
}
