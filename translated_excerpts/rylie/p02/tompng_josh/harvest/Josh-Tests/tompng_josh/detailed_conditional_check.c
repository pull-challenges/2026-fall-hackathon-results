#include <stdio.h>

int main() {
    int H = 44100;
    int a_period = H * 60;
    int a = H / 4;
    int H_40 = H * 40;
    
    printf("Detailed conditional check for music block:\n");
    printf("Condition: c >= 0 && (c %% a) == 0 && c <= (H*40)\n");
    printf("where a = H/4 = %d, H*40 = %d\n\n", a, H_40);
    
    printf("At i=441000:\n");
    int i = 441000;
    int c = (i - H*10) % a_period;
    int cond1 = c >= 0;
    int cond2 = (c % a) == 0;
    int cond3 = c <= H_40;
    int full = cond1 && cond2 && cond3;
    
    printf("  c = (%d - %d) %% %d = %d\n", i, H*10, a_period, c);
    printf("  c >= 0: %d\n", cond1);
    printf("  c %% a == 0: %d (c %% %d = %d)\n", cond2, a, c % a);
    printf("  c <= H*40: %d (c <= %d)\n", cond3, H_40);
    printf("  Full condition: %d && %d && %d = %d\n\n", cond1, cond2, cond3, full);
    
    // Also check how j_idx is computed
    int j_idx = c / a;
    printf("  j_idx = c / a = %d / %d = %d\n", c, a, j_idx);
    
    // Check the C vs Rust behavior difference
    // C code: if( !(c<0||c%a ||c>H*40))
    // Rust code: if c >= 0 && (c % a) == 0 && c <= (H * 40)
    
    int c_condition = !(c < 0 || (c % a) != 0 || c > H_40);
    int rust_condition = (c >= 0) && ((c % a) == 0) && (c <= H_40);
    
    printf("\nC condition: !(c<0||c%%a||c>H*40) = !(%d || %d || %d) = %d\n", 
           c < 0, c % a, c > H_40, c_condition);
    printf("Rust condition: c >= 0 && c%%a == 0 && c <= H*40 = %d && %d && %d = %d\n",
           c >= 0, (c % a) == 0, c <= H_40, rust_condition);
    printf("Are they equal? %s\n", c_condition == rust_condition ? "YES" : "NO");
    
    return 0;
}
