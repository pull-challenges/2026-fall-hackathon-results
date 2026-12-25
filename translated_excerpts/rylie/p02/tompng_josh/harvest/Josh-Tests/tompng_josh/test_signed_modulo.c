#include <stdio.h>

int main() {
    int H = 44100;
    int a_period = H * 60;
    
    printf("Signed modulo behavior in C:\n\n");
    
    // For i < H*10 (like X=10)
    for (int i = 0; i <= 1; i++) {
        int val = (i - H*10);
        int c = val % a_period;
        printf("i=%d: (i - H*10) = %d, %% %d = %d\n", i, val, a_period, c);
    }
    
    printf("\nFor i >= H*10 (like X=20):\n");
    for (int i = H*10; i <= H*10+2; i++) {
        int val = (i - H*10);
        int c = val % a_period;
        printf("i=%d: (i - H*10) = %d, %% %d = %d\n", i, val, a_period, c);
    }
    
    return 0;
}
