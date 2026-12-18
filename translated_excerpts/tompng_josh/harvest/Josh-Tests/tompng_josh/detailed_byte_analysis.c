#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>

int main(int argc, char *argv[]) {
    if (argc < 3) return 1;
    
    FILE *f1 = fopen(argv[1], "rb");
    FILE *f2 = fopen(argv[2], "rb");
    
    int32_t sample_c, sample_rust;
    int sample_num = 0;
    
    // Skip WAV header (44 bytes)
    fseek(f1, 44, SEEK_SET);
    fseek(f2, 44, SEEK_SET);
    
    // Read and compare samples
    int diffs = 0;
    while (fread(&sample_c, 4, 1, f1) && fread(&sample_rust, 4, 1, f2)) {
        if (sample_c != sample_rust) {
            if (diffs < 20) {  // Print first 20 differences
                printf("Sample %d: C=0x%08x (%d) Rust=0x%08x (%d) diff=%d\n", 
                       sample_num, (uint32_t)sample_c, sample_c, (uint32_t)sample_rust, 
                       sample_rust, sample_rust - sample_c);
            }
            diffs++;
            if (diffs > 100) break;
        }
        sample_num++;
    }
    
    printf("First %d differences in %d samples\n", diffs, sample_num);
    
    fclose(f1);
    fclose(f2);
    return 0;
}
