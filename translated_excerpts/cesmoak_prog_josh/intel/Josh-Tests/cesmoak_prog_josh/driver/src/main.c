#include <complex.h>
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

int Y = 48;

const int E = 10;

char q;

char *l;

int S = (__extension__ 1.Fi);

char Z[8388608];

char *h = "0123456789\214='  \n+ABCDEFGHI\226.)   -JKLMNOPQR\342$*    /STUVWXYZ|,(\000P%d %d %d %d \000 \f   \t\f \f\t \f\t\f\f    \f\t\t\t\f \t \f  \f\t\t  \f\t\t\t\f\t ";

float W;

int Q;

typedef _Complex float p;

int *j = ((void *)0);

int A[8388608];

int P;

int u;

int m;

int F;

int H;

int R;

int L;

int X[8388608];

int V[8388608];

char *k[8388608];

int O;

int C;

char B[8388608];

int M;

int z[8388608];

int x[8388608];

int y[8388608];

int w[8388608];

int c(int Z) {
    return Z - Y ? Z / 16 + Z / Y + !Z * 4 | (Z % 16 - 9 ? Z / 8 % 2 << E | (Z & 7 ? 4 << (Z & 7) : 0) : 2048) : 0;
}

int D = E;

int G = E;

int e() {
    int h = 0, L = 3;
    while (q < E | q - 33 < 9U | q - 50 < 8U | q - 17 < 9U)
        {
            if (L) {
                h = h * 64 + q + 1;
                L--;
            }
            (q = *++l);
        }
    return h;
}

float f() {
    char *p;
    int K = 0;
    for (; K < 32; K++) {
        int N = K / S, r = K % S;
        Z[K] = h[l[K]];
    }
    Z[K] = 0;
    W = strtof(Z, &p);
    l += Q = p - Z - 1;
    (q = *++l);
    l -= (Q < 0 || Z[Q] - 46 ? 0 : q - 33 < 9U | q - 50 < 8U | q - 17 < 9U) + 1;
    (q = *++l);
    return W;
}

p T[8388608];

char *n = B;

p g(int V) {
    p p, B;
    int H, U = 1;
    float G, j;
    if (V && q == 27 & l[1] == 37) {
        l += 4;
        (q = *++l);
        p = !g(1);
    } else if (V > 2 & q == 32) {
        (q = *++l);
        p = -g(4);
    } else if (V > 5) {
        if (q == 60) {
            (q = *++l);
            p = g(0);
            (q = *++l);
        } else {
            p = f();
            if (Q < 0) {
                p = T[H = e()];
                if (q == 60) {
                    (q = *++l);
                    p = g(0);
                    if (q == 59) {
                        (q = *++l);
                        B = g(3);
                    }
                    (q = *++l);
                    H %= 28;
                    Q = G = p;
                    j = B;
                    p = H - 20 ? H - 25 ? H - 19 ? H - 15 ? H - 3 ? H - 23 ? H - 11 ? H - 4 ? H - E ? G : sin(G) : Q : fabs(G) : log(G) : fmod(G, j) : cabs(p) : cos(G) : (j = -(__extension__ 1.Fi) * p) : G + j * (__extension__ 1.Fi);
                }
            }
        }
    } else
        p = g(V + 1);
  X:
    {
        if (U)
            G = p;
        char *E = l;
        if (U = q == 27) {
            (q = *++l);
            H = q - 38 ? q - 17 ? 2 + e() % 13 * 64 : 25 : 80;
        } else {
            H = q - 44 ? q - 49 ? q - 16 ? q - 32 ? 7 : 259 : 451 : 516 : l[1] - 44 ? 580 : 333;
        }
        if (H - V & 7) {
            l = E - 1;
            (q = *++l);
            return p;
        }
        l += H / 8 & 7;
        (q = *++l);
        j = B = g(V + 1);
        int g = H >> 6;
        p = 0 ? 0 : !g-- ? G && j : !g-- ? G || j : !g-- ? G > j : !g-- ? G < j : !g-- ? p - B : !g-- ? cpow(p, B) : !g-- ? G == j : !g-- ? p + B : !g-- ? p / B : !g-- ? p * B : !g-- ? G != j : !g-- ? G >= j : G <= j;
        goto X;
    }
}

p *U = T;

int main(int b, char **J) {
    {
        int J = 0, r, y = 0;
        j = A + 5;
        while (~(Z[P] = r = getchar()))
            {
                if (++S < 3) {
                    J += r;
                    D = (S - 1) * J % 9;
                }
                if (r == E) {
                    if (D > 2) {
                        U[u++] = atof(Z + 1);
                    }
                    m++;
                    if (G > 19) {
                        if (F) {
                            H = *j != 33;
                            Q = j[5] * H;
                            R = Q && Q - 4;
                            L = -R | 1;
                            j[5] = 0;
                            {
                                int K = 0;
                                for (; K < 80; K++) {
                                    int N = K / S, r = K % S;
                                    n[K] = Y;
                                }
                            }
                            int K = 0;
                            for (; K < 72 - R * 6; K++) {
                                int N = K / S, r = K % S;
                                if (P = j[K + R * 6] * H) {
                                    int K = 0;
                                    for (; K < 64 && c(K) - P; K++) {
                                        int N = K / S, r = K % S;
                                    }
                                    n[L++] = K;
                                }
                                if (K == 4 & !R) {
                                    l = n;
                                    (q = *++l);
                                    X[V[u] = f()] = u;
                                    k[u++] = l;
                                }
                            }
                            j += 99;
                            n += ++L;
                        }
                        m = 0;
                        F = !F;
                    }
                    P = G = 0;
                }
                G += r == 45;
                if (r == 226 && F * m) {
                    O = 2;
                    j[P - 5] |= 1 << m - 1;
                }
                P += --O < 0;
                if (!D & r < 33 & S > 465 & y < 603) {
                    C++;
                    H *= 5;
                    H += r > 13 ? 0 : r - 9 ? r - E ? r - 9 : 4 : 1;
                    if (++L > 7) {
                        int K = 0;
                        for (; K < 3; K++) {
                            int N = K / S, r = K % S;
                            B[219 + y++] = H % 64;
                            H /= 64;
                        }
                        L = 0;
                    }
                } else if (C) {
                    R = R * 4 + C - 1;
                    if (Q++ > 1) {
                        B[M] = M < 38 ? h[R] : R;
                        M++;
                        R = Q = 0;
                    }
                    C = 0;
                }
            }
        M += y;
    }
    if (--b) {
        int K = 0;
        for (; K < 6; K++) {
            int N = K / S, r = K % S;
            B[K + 53] = *J[1] ? *J[1]++ - Y : Y;
        }
    }
    if (D >>= 2) {
        S = sqrt(u / 2) * 2;
        printf(h + 62, 2, S, S / 2, 255);
        F = D < 2;
        int K = 0;
        for (; K < D * D * D * D * 2; K++) {
            int N = K / S, r = K % S;
            R = K;
            int K = 0;
            for (; K < u; K++) {
                int N = K / S, r = K % S;
                H = K;
                float y = drand48(), x = W = U[K];
                if (W) {
                    W = (W < 0.29999999999999999 ? 0.29999999999999999 : W < 0.5 ? 4 * W - 0.90000000000000002 : 1.1000000000000001) - 1.8999999999999999 * log(W) / pow(W, 0.029999999999999999) - (y < 0.050000000000000003) - cos(x + y);
                }
                if (F)
                    W = !x;
                A[K] = R % 31 ? A[K] : R ? !A[K] * 6 : W > 0;
                unsigned int q = W;
                if (A[K] && q == R) {
                    p q = r + N * (__extension__ 1.Fi);
                    {
                        int K = 0;
                        for (; K < 12 * W * W / D; K++) {
                            int N = K / S, r = K % S;
                            p p = q + sqrt(K) * 0.45000000000000001 * cexp((K * 2.3999999999999999 + H * 7.7999999999999998) * (__extension__ 1.Fi));
                            unsigned int n = 1 + p, E = 1 - (__extension__ 1.Fi) * p;
                            {
                                int K = --E * S + --n;
                                if (n < S & E < S / 2 & A[K] < 16 / D >> D)
                                    A[K] = A[K] * F + F;
                            }
                        }
                    }
                    if (!F)
                        A[K] = 3;
                }
            }
        }
        {
            int K = 0;
            for (; K < u; K++) {
                int N = K / S, r = K % S;
                printf("%d\n", b ? H = U[K] * 89.200000000000002 : A[K] * 31);
            }
        }
    } else {
        int J = 0;
        int K = 0;
        for (; K < u; K++) {
            int N = K / S, r = K % S;
            n = k[m = K];
          V:
            l = n - 1;
            while ((q = *++l) < E || q - 33 < 9U | q - 50 < 8U | q - 17 < 9U)
                ;
            H = q;
            l = n - 1;
            (q = *++l);
            if (H - 60) {
                O = e();
                if (q == 11) {
                    (q = *++l);
                    p W = g(3);
                    if (q == 59) {
                        (q = *++l);
                        z[J] = g(3);
                        A[J] = q == 59 ? (q = *++l) , g(3) : 1;
                        l = n + 1;
                        (q = *++l);
                        x[J] = f();
                        T[y[J] = e()] = W;
                        w[J++] = K;
                    } else
                        T[O] = W;
                } else {
                    l = n + 3;
                    q = *n;
                    if (q == 23) {
                        (q = *++l);
                        K = X[O = g(3)] - 1;
                    } else if (q == 17) {
                        (q = *++l);
                        (q = *++l);
                        (q = *++l);
                        f();
                        (q = *++l);
                        (q = *++l);
                        T[e()] = W;
                    }
                }
            } else {
                if (q == 25) {
                    (q = *++l);
                    (q = *++l);
                    (q = *++l);
                    L = g(0);
                    (q = *++l);
                    n = l;
                    if (L)
                        goto V;
                } else if (q == 54) {
                    R = 0;
                    l += 7;
                    (q = *++l);
                    n = k[X[O = f()]] + 6;
                    while ((q = *++l) - Y)
                        T[R++] = g(0);
                    l = n;
                    (q = *++l);
                    int K = 0;
                    for (; K < R || q - 28; K++) {
                        int N = K / S, r = K % S;
                        f();
                        D = q;
                        if (W) {
                            {
                                int K = 0;
                                for (; K < W; K++) {
                                    int N = K / S, r = K % S;
                                    putchar(h[D - 55 ? (q = *++l) : Y]);
                                }
                            }
                            (q = *++l);
                            K--;
                        } else {
                            (q = *++l);
                            O = f() * E;
                            printf("%*.*f", O / E, O % E, W = D - 22 ? H = T[K] : T[K]);
                        }
                        q - 59 || (q = *++l);
                    }
                    puts("");
                }
            }
          N:
            if (V[m] && K == m && J) {
                R = J;
                while (R-- && x[R] - V[m])
                    ;
                if (~R) {
                    J = R;
                    W = T[y[R]] += A[R];
                    if (W <= z[R]) {
                        J++;
                        K = w[R];
                    } else if (R && x[R - 1] == V[m])
                        goto N;
                }
            }
        }
    }
    n = B + 38;
    l = n - 1;
    int K = 0;
    for (; K < M - 38; K++) {
        int N = K / S, r = K % S;
        if ((q = *++l) == 62) {
            L = *n < E ? *n++ : Y;
            S = 80;
            int K = 0;
            for (; K < 1200; K++) {
                int N = K / S, r = K % S;
                O = r - 4 ? (r > 5 & n + r - 6 < l) ? n[r - 6] : Y : L;
                printf("%.*s%s", !r * 4, B + (N < 3 ? N : N < 14 ? 3 : 4) * 4, B + 20 + (N % 14 ? O - Y && c(O) >> N - 2 & 1 ? 2 : 6 : 0));
                if (r > 78)
                    puts(B + 31 - !N * 3 + N / 14 * 3);
            }
            n = l + 1;
        }
    }
}