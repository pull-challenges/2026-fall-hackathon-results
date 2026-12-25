import struct

with open('test_c_x20.wav', 'rb') as f:
    c_data = f.read()
with open('test_rust_x20.wav', 'rb') as f:
    rust_data = f.read()

H = 44100

# Find first divergence at byte level
print("Detailed byte-level analysis around first divergence:\n")

first_diff_byte = None
for i in range(44, len(c_data)):
    if c_data[i] != rust_data[i]:
        first_diff_byte = i
        break

if first_diff_byte:
    sample_num = (first_diff_byte - 44) // 4
    byte_in_sample = (first_diff_byte - 44) % 4
    
    print(f"First difference at byte {first_diff_byte}")
    print(f"Sample #{sample_num}, byte {byte_in_sample} of 4")
    print(f"Iteration i={sample_num} (sample_num == i in the main loop)")
    print(f"Time: {sample_num / H:.6f} seconds")
    print(f"\nX=10 ends at sample {10 * H} = time 10.000000 seconds")
    print(f"First divergence at sample {sample_num} = time {sample_num/H:.6f} seconds")
    print(f"Offset from X=10 boundary: {sample_num - 10*H} samples = {(sample_num - 10*H)/H:.6f} seconds")
    
    # Check which channel and what values
    sample_offset = 44 + sample_num * 4
    c_l = struct.unpack('<h', c_data[sample_offset:sample_offset+2])[0]
    c_r = struct.unpack('<h', c_data[sample_offset+2:sample_offset+4])[0]
    r_l = struct.unpack('<h', rust_data[sample_offset:sample_offset+2])[0]
    r_r = struct.unpack('<h', rust_data[sample_offset+2:sample_offset+4])[0]
    
    print(f"\nSample values (16-bit signed integers):")
    print(f"  Left:  C={c_l:6d} (0x{c_l & 0xffff:04x}), Rust={r_l:6d} (0x{r_l & 0xffff:04x})")
    print(f"  Right: C={c_r:6d} (0x{c_r & 0xffff:04x}), Rust={r_r:6d} (0x{r_r & 0xffff:04x})")
    
    # Bit analysis
    print(f"\nBit-level difference:")
    for ch_name, c_val, r_val in [("Left", c_l, r_l), ("Right", c_r, r_r)]:
        if c_val != r_val:
            xor = (c_val ^ r_val) & 0xffff
            print(f"  {ch_name}: XOR = 0x{xor:04x} (bit {(xor & -xor).bit_length() - 1})")

