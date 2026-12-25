#include <stdio.h>
#include <stdlib.h>

int main(int argc, char *argv[]) {
    if (argc < 3) return 1;
    
    FILE *f1 = fopen(argv[1], "rb");
    FILE *f2 = fopen(argv[2], "rb");
    
    long matches = 0, diffs = 0, first_diff = -1;
    int byte1, byte2;
    long pos = 0;
    
    while ((byte1 = fgetc(f1)) != EOF && (byte2 = fgetc(f2)) != EOF) {
        if (byte1 == byte2) {
            matches++;
        } else {
            diffs++;
            if (first_diff == -1) first_diff = pos;
        }
        pos++;
    }
    
    while ((byte1 = fgetc(f1)) != EOF) {
        diffs++;
        pos++;
    }
    while ((byte2 = fgetc(f2)) != EOF) {
        diffs++;
        pos++;
    }
    
    double pct = matches * 100.0 / (matches + diffs);
    printf("Compared %ld bytes: %ld match (%.2f%%), %ld differ, first diff at byte %ld\n", 
           matches + diffs, matches, pct, diffs, first_diff);
    
    return 0;
}
