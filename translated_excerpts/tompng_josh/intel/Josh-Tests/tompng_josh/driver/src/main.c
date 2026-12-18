#include <stdio.h>
#include <time.h>
#include <math.h>
#include <stdlib.h>

double F(double *s, double e, double x, double y, double v) {
    double f[] = {e, e * e, e * e * e}, t;
    t = s[0];
    s[0] = (s[0] * x - s[0 + 1] * y) * f[0 / 2] + v;
    s[0 + 1] = (t * y + s[0 + 1] * x) * f[0 / 2];
    t = s[2];
    s[2] = (s[2] * x - s[2 + 1] * y) * f[2 / 2] + v;
    s[2 + 1] = (t * y + s[2 + 1] * x) * f[2 / 2];
    t = s[4];
    s[4] = (s[4] * x - s[4 + 1] * y) * f[4 / 2] + v;
    s[4 + 1] = (t * y + s[4 + 1] * x) * f[4 / 2];
    return sqrt(1 - e) * 20 * (s[0] - 2 * s[2] + s[4]);
}

double *I[13];

int V[13];

double *J[195];

int W[195];

int P = 13;

int H = 44100;

int L = sizeof(double);

int X;

int U[6];

double N[3];

double Q;

double S;

double T;

double M[6];

double K[18][6];

double O[10];

void G(int a) {
    double **b = I, *o, g, c, d, e, f;
    for (int *p = V, l, h, i = 0, j, k, m, n; i < 15 - 5 * a; i++ , b = J + l , p = W + l)
        for (k = P , l = i * k; k--;) {
            h = rand() % P;
            c = a ? (d = (double)rand() / 2147483647 * H / 2 , e = 1 , f = 1 + (double)rand() / 2147483647 / 5 , 0.29999999999999999) : (d = (0.20000000000000001 + (double)rand() / 2147483647) * H / 3 * pow(1.1000000000000001, i) , e = 1.2 + (double)rand() / 2147483647 / 10 , f = 1.3 + (double)rand() / 2147483647 / 5 , 0.5);
            if (rand() % 2)
                g = e , e = f , f = g;
            g = c + (double)rand() / 2147483647;
            c += (double)rand() / 2147483647;
            J[l + k] = o = calloc(W[l + k] = j = fmax(p[k] / e, p[h] / f + d) + 1, L);
            while (j--)
                m = j * e , n = fmax(j - d, 0) * f , o[j] = g * (m < p[k] ? b[k][m] : 0) + c * (n < p[h] ? b[h][n] : 0);
        }
}

int main(int _, char **A) {
    double x, y, z, e, f[7], g;
    int a, b, c, d, i, j, k, h[] = {750912, 619552, 553760, 685360}, n[256], o, l, m, t, u;
    char *v = "sound.wav", *B;
    for (srand(time(0)); *++A; a = a && !*B ? X ? (srand(a) , 0) : (X = a * H) : (v = *A , 0))
        a = strtol(*A, &B, 0);
    X = X ? X : H * 300;
    for (k = P; k--;) {
        double s[6] = {0};
        I[k] = calloc(V[k] = j = 28098, L);
        for (i = 0; i < j; i++)
            I[k][i] = F(s, 0.998, 0.99950000000000006, 0.031600000000000003, (double)rand() / 2147483647 - 0.5) * pow(0.10000000000000001, i * 8. / H) - 7.9999999999999996E-6;
    }
    G(0);
    for (k = P; k--;) {
        I[k] = calloc(3.0E+5, L);
        for (i = 15; i--;) {
            a = i * P + (k + i) % P;
            b = rand() % 3000;
            for (j = W[a]; j--; V[k] = fmax(V[k], j + b + 1))
                I[k][j + b] += J[a][j] * pow(0.63, i);
        }
    }
    G(1);
    {
        FILE *w = v[0] - 45 ? fopen(v, "wb") : stdout;
        int C[] = {1179011410, X * 4 + 36, 1163280727, 544501094, 16, 131073, H, H * 4, 1 << 20 | 4, 1635017060, X * 4};
        for (i = 0; i < 44; i++)
            fputc(C[i / 4] >> i % 4 * 8, w);
        for (i = 0; i < X; i++) {
            for (k = 3; k--; U[k]++) {
                if (!(j = U[k + 3]) || U[k] > W[j])
                    j = U[k + 3] = 4 * P + rand() % (6 * P) , N[k] = 1 + (double)rand() / 2147483647 / 3 , U[k] = 0;
                a = U[k] * N[k];
                f[k] = a < W[j] ? J[j][a] : 0;
            }
            Q = Q * 0.95999999999999996 + (double)rand() / 2147483647 - 0.5;
            S = S * 0.98999999999999999 + (x = (double)rand() / 2147483647 - 0.5);
            T = T * 0.80000000000000004 + x;
            e = F(M, 0.69999999999999996, 0.70999999999999996, 0.70999999999999996, (double)rand() / 2147483647 - 0.5) * 0.59999999999999998 + 11 * (M[1] - 2 * M[3] + M[5]);
            for (k = 4; k--;)
                f[k + 3] = F(K[k], 1 - 1.0000000000000001E-5, 1, 0, (double)rand() / 2147483647 - 0.5);
            if (i % (a = H * 60) < 1)
                l = rand() % 4 , m = 8 + rand() % 4 , m += m > 10 , t = 2 + rand() % 10 , u = 2 + rand() % 10 , o = 0;
            g = 0;
            c = (i - H * 10) % a;
            a = H / 4;
            j = c / a;
            if (!(c < 0 || c % a || c > H * 40)) {
                x = fmin(1, (H * 45 - c) * 0.10000000000000001 / H);
                a = o < m ? -1 : n[o - m];
                b = j % (d = m * 8) < m;
                a = b ? o < d ? -1 : n[o - d] : a;
                a = a < 0 || (j % (m * 4) < m && !b ? (double)rand() / 2147483647 < 0.5 : (double)rand() / 2147483647 < 0.20000000000000001) ? rand() % 5 : a;
                a = (double)rand() / 2147483647 < 0.10000000000000001 ? a % 5 + 5 : a;
                n[o++] = a;
                b = (H * 40 - c) < 8. * H * (double)rand() / 2147483647;
                d = j % m;
                c = d * t % P;
                if (c < 3 + ((j / m / 2 ^ u) % 4) || ((j + u) / m % 2 && c > 11)) {
                    if (b)
                        O[0] += x * (double)rand() / 2147483647;
                    else if ((O[a] += x * (double)rand() / 2147483647 , c = d % 3) && (c = o - 7 - 6 * c) >= 0)
                        O[n[c]] += x * (double)rand() / 2147483647;
                }
                O[0] += 0.40000000000000002 * x * !d;
            }
            for (k = 10; k--;)
                g += sin(pow(2, k / 5 + (h[l] >> k % 5 * 4) % 16 / 12.) / 48 * i) * F(K[k + 8], 0.98999999999999999, 1, 0, O[k] *= 1 - 4.0000000000000003E-5);
            for (k = 2; k--; fputc(j = z * z * (3 - 2 * z) * x / sqrt(1 + x * x) * 32768, w) , fputc(j >> 8, w)) {
                j = 2 * k - 1;
                x = f[0] + (f[1] + f[2]) / 2 + (f[1] - f[2]) * j / 5;
                y = F(K[k + 4], 1 - 1.0E-4, 1, 0, fabs(x));
                x += y * T / 1.0E+4 + F(K[k + 6], 1 - 5.0000000000000002E-5, 1, 0, y) * e / 1.0E+7 + (Q * pow(1.5, f[3] + j * f[5] / 9) + S * pow(1.5, f[4] + j * f[6] / 9)) / 32;
                x = x / 9 + g / 400;
                z = fmin(i / 1.0E+5, fmin((X - i) / 2.0E+5, 1));
            }
        }
        fclose(w);
    }
}