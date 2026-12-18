import struct

with open('test_c_x20.wav', 'rb') as f:
    c_data = f.read()
with open('test_rust_x20.wav', 'rb') as f:
    rust_data = f.read()

H = 44100
a_period = H * 60
a = H // 4

# Map samples to iterations and check music block execution
print("Mapping samples to loop iterations and music block execution:\n")
print("Sample | Iteration | c-value | c>=0? | c%a==0? | c<=H*40? | Music Block? | Match?")
print("-" * 85)

for sample_i in range(440998, 441020):
    i = sample_i
    c = (i - H*10) % a_period
    
    # Handle negative modulo for display
    c_display = c if c >= 0 else c - a_period
    
    music_block_exec = (c >= 0) and ((c % a) == 0) and (c <= H*40)
    
    # Get sample values
    byte_offset = 44 + sample_i * 4
    if byte_offset + 4 <= len(c_data):
        c_l = struct.unpack('<h', c_data[byte_offset:byte_offset+2])[0]
        c_r = struct.unpack('<h', c_data[byte_offset+2:byte_offset+4])[0]
        r_l = struct.unpack('<h', rust_data[byte_offset:byte_offset+2])[0]
        r_r = struct.unpack('<h', rust_data[byte_offset+2:byte_offset+4])[0]
        
        match = "✓" if (c_l == r_l and c_r == r_r) else "✗"
        
        print(f"{sample_i:<6} | {i:<9} | {c:<7} | {str(c>=0):<5} | {str((c%a)==0 if c>=0 else False):<7} | {str(c<=H*40 if c>=0 else False):<8} | {'YES' if music_block_exec else 'NO':<12} | {match}")

