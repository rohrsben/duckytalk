Duckytalk is a program that sends commands to DuckyPads

# Roadmap
- Implement reading from device

# Installation
- Nix: add this repo to your flake inputs
- Native: currently not on cargo, so clone the repo and run `cargo install`

# Usage
If you only have one DuckyPad, just run some commands. If you have only one of each gen, add an `--og` or `--pro` flag. If you have many, check the serial numbers using `duckytalk --list` and then target specific DuckyPads using `duckytalk --serial <serial number>`.

Whether sending a command via cli or json, if on linux, you'll either need to use `sudo` or add a udev rule to talk to the the device. See [the udev section here](https://dekunukem.github.io/duckyPad-Pro/doc/linux_macos_notes.html#linux) for more info. If using the recommended rules, make sure to add your user to the `plugdev` group.

## Cli
A number of the simpler commands are implemented over the cli: `next`, `prev`, `sleep`, `wake`, `by-index`, `by-name`, `reset`

See the help menu for a full explanation.

Example: `duckytalk sleep`

## Json
All commands are implemented via json when piped via stdin. See the [official hid api](https://github.com/duckyPad/duckyPad-Profile-Autoswitcher/blob/master/HID_details.md) for usage details and why you might want to use some of these.
Responses from the duckypad are not yet implemented (check back after christmas), but will be in json as well.
- No-arg commands: `next`, `prev`, `query`, `sleep`, `wake`
  - Example with next: `echo '{"command": "next"}' | duckytalk`
 
- `by-index`: switch to a profile using its index
```
{
  "command": "by-index",
  "profile": 5
}
```

- `by-name`: switch to a profile using its name
```
{
  "command": "by-name",
  "profile": "Firefox"
}
```

- `dump`: dump the duckypad's global values
```
{
  "command": "dump",
  "index": 2
}
```

- `reset`: reset the ducky pad, optionally in usb-mount mode
```
{
  "command": "reset",
  "msc": true // defaults to false if omitted
}
```

- `rgb`: change the color of an led
```
{
  "command": "rgb",
  "led": 0,
  "rgb": [255, 0, 0]
}
```

- `rtc`: set the duckypad's real time clock
```
{
  "command": "rtc",
  "time": 1797746440,
  "offset": 0
}
```

- `write`: write a value to a PGV
```
{
  "command": "write",
  "index": 10,
  "values": [ 1, 1, 2, 3 ] // see the link above to understand why this is a list
}
