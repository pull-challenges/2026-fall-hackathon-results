#include <stdio.h>

int main() {
    int H = 44100;
    int a_period = H * 60;  // 2646000
    
    printf("C modulo behavior:\n");
    printf("H=44100, a_period=2646000\n\n");
    
    // X=10
    printf("X=10 (i < 441000):\n");
    for (int i = 0; i <= 440999; i = (i == 0) ? 100000 : (i == 100000) ? 440000 : (i == 440000) ? 440999 : 999999) {
        int c = (i - H*10) % a_period;
        printf("  i=%d, c=(i-%d)%%%d = %d\n", i, H*10, a_period, c);
        if (i == 440999) break;
    }
    
    printf("\nX=20 (i >= 441000):\n");
    for (int i = 441000; i <= 441009; i++) {
        int c = (i - H*10) % a_period;
        printf("  i=%d, c=(i-%d)%%%d = %d\n", i, H*10, a_period, c);
        if (i == 441009) {
            for (int j = 441009; j < 441020; j++) {
                int c = (j - H*10) % a_period;
                if (j == 441009) continue;
                printf("  i=%d, c=(i-%d)%%%d = %d\n", j, H*10, a_period, c);
            }
            break;
        }
    }
    
    return 0;
}
