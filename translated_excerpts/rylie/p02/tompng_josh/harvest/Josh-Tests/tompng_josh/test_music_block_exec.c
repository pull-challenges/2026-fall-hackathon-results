#include <stdio.h>
#include <stdlib.h>

int main() {
    // Check music block condition more carefully
    
    int H = 44100;
    int P = 13;
    int a_period = H * 60;
    int a = H / 4;
    
    // At i=441000
    int i = 441000;
    int c = (i - H * 10) % a_period;
    int j_idx = c / a;
    
    printf("At i=441000:\n");
    printf("  c = (441000 - 441000) %% %d = %d\n", a_period, c);
    printf("  j_idx = %d / %d = %d\n", c, a, j_idx);
    printf("  c >= 0: %d\n", c >= 0);
    printf("  (c %% a) == 0: %d\n", (c % a) == 0);
    printf("  c <= (H * 40): %d\n", c <= H * 40);
    printf("  Music block executes: %d\n", (c >= 0) && ((c % a) == 0) && (c <= H * 40));
    
    // Check if maybe the C code has different operator precedence
    printf("\nC code: if( !(c<0||c%%a ||c>H*40))\n");
    int c_cond = !(c < 0 || (c % a) != 0 || c > H * 40);
    printf("  Result: %d\n", c_cond);
    
    printf("\nRust code: if c >= 0 && (c %% a) == 0 && c <= (H * 40)\n");
    int r_cond = (c >= 0) && ((c % a) == 0) && (c <= H * 40);
    printf("  Result: %d\n", r_cond);
    
    printf("\nAre they the same? %s\n", c_cond == r_cond ? "YES" : "NO");
    
    return 0;
}
