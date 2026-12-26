Duckytalk is a program that sends commands to DuckyPads

# Installation
- Nix: add this repo to your flake inputs
- Native: currently not on cargo, so clone the repo and run `cargo install`

# Usage
If you only have one DuckyPad, just run some commands. If you have only one of each gen, add an `--og` or `--pro` flag. If you have many, check the serial numbers using `duckytalk --list` and then target specific DuckyPads using `duckytalk --serial <serial number>`.

Whether sending a command via cli or json, if on linux, you'll either need to use `sudo` or add a udev rule to talk to the the device. See [the udev section here](https://dekunukem.github.io/duckyPad-Pro/doc/linux_macos_notes.html#linux) for more info. If using the recommended rules, make sure to add your user to the `plugdev` group.

## Cli
A number of the simpler/more useful commands are implemented over the cli: `next`, `prev`, `sleep`, `wake`, `by-index`, `by-name`, `reset`

See the help menu for a full explanation. Errors exit the program with exit-code 1.

Example: `duckytalk sleep`

## Json
All commands are implemented via json when piped via stdin. See the [official hid api](https://github.com/duckyPad/duckyPad-Profile-Autoswitcher/blob/master/HID_details.md) for usage details and why you might want to use some of these.
- No-arg commands: `next`, `prev`, `sleep`, `wake`
  - Example with next: `echo '{"command": "next"}' | duckytalk`
  - Output: `{"success": bool}`

<details>
  <summary> <code>by-index</code> </summary>
  Usage
  
  ```jsonc
    {
      "command": "by-index",
      "profile": 1 // u8
    }
  ```

  Output
  
  ```jsonc
  {
    "success": true // bool
  }
  ```
</details>

<details>
  <summary> <code>by-name</code> </summary>
  Usage
  
  ```
    {
      "command": "by-name",
      "profile": string
    }
  ```

  Output
  
  ```
  {
    "success": bool
  }
  ```
</details>

<details>
  <summary> <code>dump</code> </summary>
  Usage
  
  ```
    {
      "command": "dump",
      "index": u8, 0-31 inclusive
    }
  ```

  Output
  
  ```
  {
    "success": bool,
    "index": u8,
    "globals": [ list of u32 ], fifteen u32s starting from index
  }
  ```

  Note that there are always 15 numbers in `globals`, even if this would extend past the DuckyPad's 32 global values. No error is provided if the index or any returned values are out of bounds.
</details>

<details>
  <summary> <code>reset</code> </summary>
  Usage
  
  ```
    {
      "command": "reset",
      "msc": bool, defaults to false
    }
  ```

  Output
  
  ```
  {
    "success": true
  }
  ```

  Always outputs a success. Check manually to make sure command worked.
</details>

<details>
  <summary> <code>rgb</code> </summary>
  Usage
  
  ```
    {
      "command": "rgb",
      "led": u8, 0-19 inclusive
      "rgb": [u8, u8, u8]
    }
  ```

  Output
  
  ```
  {
    "success": bool
  }
  ```
</details>

<details>
  <summary> <code>rtc</code> </summary>
  Usage
  
  ```
    {
      "command": "rtc",
      "time": u32, unix timestamp
      "offset": u16, offset from UTC in minutes
    }
  ```

  Output
  
  ```
  {
    "success": bool
  }
  ```
</details>

<details>
  <summary> <code>write</code> </summary>
  Usage
  
  ```
    {
      "command": "write",
      "index": u8, first index to write to
      "values": [ list of u32 ], 1-15 values inclusive 
    }
  ```

  Output
  
  ```
  {
    "success": bool
  }
  ```
</details>

<details>
  <summary> <code>query</code> </summary>
  Usage
  
  ```
    {
      "command": "query", 
    }
  ```

  Output
  
  ```
  {
    "success": bool,
    "fw_major": u8,
    "fw_minor": u8,
    "fw_patch": u8,
    "hw_revision": u8,
    "serial": u32,
    "profile": u8,
    "asleep": bool,
    "rtc_offset": u16,
    "rtc_timestamp": u32
  }
  ```
</details>
