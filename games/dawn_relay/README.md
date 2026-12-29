# Dawn Relay

An original two-leg Mode 7 time-attack game. Deliver a relay through the green
valley and twilight ridge before the timer expires.

- **A or B:** accelerate. **Y:** brake. **Left / Right:** steer.
- Follow the curved asphalt; rough shoulders reduce speed.
- Cross cyan centre strips for a short boost.
- Finish each leg before time expires. The score is the sum of the remaining
  time (gameplay updates), displayed on the victory screen. The twilight leg
  uses an explicitly authored 260-update time limit. Start retries a failed leg; at the title B resumes
  the last completed-stage checkpoint if available.
- Real S-PPU Mode 7 8bpp map, HDMA scanline projection and native OBJ text/car.

```sh
cargo run -q -- build --spec games/dawn_relay/spec.json --levels games/dawn_relay/levels.txt -o dawn.sfc --strict --replay games/dawn_relay/campaign.json
```
