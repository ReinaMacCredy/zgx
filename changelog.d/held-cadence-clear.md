---
section: performance
---
- **One late frame no longer halves the frame rate of the next several** (zgx-desktop, macOS above 60 Hz): after a slip, frames kept to every other refresh until eight in a row were ready 1.5 ms early. A frame ready 3 ms early or more now takes the coming refresh at once; frames ready near their point still keep the later cadence. Streaming a reply at 120 Hz, 15% of frames came more than 12.5 ms after the last, 23% before (four runs each), and the pace changed no more often.
