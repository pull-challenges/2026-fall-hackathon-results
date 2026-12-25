#include <stdio.h>
#include <stdlib.h>

int main() {
    int H = 44100;
    int a_period = H * 60;
    int a = H / 4;
    
    printf("Checking music generation block: if(c>=0 && (c%%a)==0 && c<=(H*40))\n");
    printf("H=%d, a_period=%d, a=%d\n\n", H, a_period, a);
    
    // Check a few key samples for X=10
    printf("X=10 samples:\n");
    for (int i = 440999; i <= 441000; i++) {
        int c = (i - H*10) % a_period;
        int cond = (c >= 0) && ((c % a) == 0) && (c <= H*40);
        printf("  i=%d: c=%d, c>=0? %d, c%%a==0? %d, cond=%d\n", i, c, c>=0, (c%a)==0, cond);
    }
    
    // Check the first samples for X=20 past the boundary
    printf("\nX=20 samples at boundary:\n");
    for (int i = 441000; i <= 441015; i++) {
        int c = (i - H*10) % a_period;
        int cond = (c >= 0) && ((c % a) == 0) && (c <= H*40);
        printf("  i=%d: c=%d, c>=0? %d, c%%a==0? %d, cond=%d\n", i, c, c>=0, (c%a)==0, cond);
    }
    
    return 0;
}
