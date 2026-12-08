use hidapi::HidApi;

fn ducky_msg() -> [u8; 64] {
    let mut bytes = [0u8; 64];

    // first actual byte is for hidapi crate, ignore it and consider the other 64 bytes
    bytes[0] = 5;
    // first byte is always 0x05

    // command value
    bytes[2] = 0x15;

    bytes
}

fn main() {
    match HidApi::new() {
        Ok(api) => {
            for d in api.device_list() {
                let v_id = 0x0483;
                let p_id = 0xd11d;
                let u_id = 0x3a;
                if d.vendor_id() == v_id && d.product_id() == p_id && d.usage() == u_id {
                    let dpad = match d.open_device(&api) {
                        Ok(dev) => dev,
                        Err(e) => {
                            println!("Couldnt open ducky: {e}");
                            break
                        }
                    };

                    let sleep_msg = ducky_msg();

                    match dpad.write(&sleep_msg) {
                        Ok(bytes_written) => println!("Wrote {bytes_written} bytes"),
                        Err(e) => {
                            println!("Failed to write: {e}");
                            break
                        }
                    };

                    // let mut ret_b = [0u8; 100];
                    // let read_result = match dpad.read(&mut ret_b) {
                    //     Ok(res) => {
                    //         println!("Read {res} bytes");
                    //         res
                    //     },
                    //     Err(e) => {
                    //         println!("Failed to read: {e}");
                    //         break
                    //     }
                    // };
                    //
                    // println!("ret_b: {:?}", ret_b);
                }
            }
        },
        Err(e) => {
            println!("Err: {e}")
        }
    }
}

