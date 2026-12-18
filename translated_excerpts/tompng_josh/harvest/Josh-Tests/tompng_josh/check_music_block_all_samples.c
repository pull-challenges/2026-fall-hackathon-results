#include <stdio.h>

int main() {
    int H = 44100;
    int P = 13;
    int a_period = H * 60;
    int a = H / 4;
    
    printf("Music block execution pattern for X=20 (samples 0-500000):\n\n");
    
    int count = 0;
    for (int i = 0; i < 500000; i++) {
        int c = (i - H * 10) % a_period;
        if (c >= 0 && (c % a) == 0 && c <= (H * 40)) {
            printf("  Music block executes at i=%d, c=%d\n", i, c);
            count++;
            if (count >= 20) {
                printf("  ...\n");
                break;
            }
        }
    }
    
    return 0;
}
