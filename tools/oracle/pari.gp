\\ What an entry is worth, by PARI. Written apart from with_mpmath.py on purpose: the two share no rule, only the meaning of an entry.
\\
\\ A value is a whole number or fraction, exact; or [y, d], a real number y that is off by less than d; or [s, L, r, 0], a whole number too long to write
\\ out, with its sign, the logarithm of its size (0 when even that is out of reach) and a function that gives its remainder (-1: not whole, -2: not known).
\\ Text stands for what is no value: "no", "ny" (not real, or not known yet), "op" (needs more precision), "un" (no precision will do).

default(parisizemax, "2G");
BP = 200; FIN = 0; ZB = 6650; SC = 0; ZLIM = 6650; WIDE = 60000; LONG = 3400000;

is_text(x) = type(x) == "t_STR";
exact(x) = type(x) == "t_INT" || type(x) == "t_FRAC";
ball(x) = type(x) == "t_VEC" && #x == 2;
long(x) = type(x) == "t_VEC" && #x == 4;
worst(a, b) = { my(o = ["op", "un", "no", "ny"]); for(i = 1, 4, if(a === o[i] || b === o[i], return(o[i]))); 0 };
\\ one part is not real: is the other one of the numbers that leave the whole without a value, whatever the first is?
beside(x, fatal) = { my(s); if(!is_text(x), for(i = 1, #fatal, s = sgn(sub(x, fatal[i])); if(is_text(s), return(s)); if(s == 0, return("no")))); "ny" };
low(x) = bitprecision(x * 1., 64);
\\ what rounding may have cost
unit(y) = if(exact(y), 0, y == 0, 2.^(exponent(y) + 4), 2.^(exponent(y) - min(BP, bitprecision(y)) + 5));
ballof(y, d) = { d = low(d) * 1.001; if(abs(y) > d, SC = max(SC, abs(exponent(y)))); [y, d] };
fine(x) = { if(x, SC = max(SC, abs(exponent(numerator(x)) - exponent(denominator(x))))); if(type(x) == "t_FRAC" && exponent(numerator(x)) + exponent(denominator(x)) > 2 * LONG, wide(x), x) };
wide(x) =
{
  if(ball(x), return(x));
  if(exact(x), my(y = x * 1.); return(ballof(y, unit(y))));
  if(x[2] === 0 || exponent(x[2][1]) > 60, return("un"));
  my(y = xexp(x[2])); if(is_text(y), y, [x[1] * y[1], y[2]]);
};

\\ -1, 0 or 1
sgn(x) =
{
  if(is_text(x), return(x));
  if(exact(x), return(sign(x)));
  if(long(x), return(x[1]));
  if(abs(x[1]) > x[2], return(sign(x[1])));
  if(FIN && x[2] < 2.^-ZLIM && (x[1] == 0 || abs(x[1]) < 2.^-ZLIM), if(LEFT, "un", 0), "op");
};

neg(x) = if(is_text(x), x, exact(x), -x, ball(x), [-x[1], x[2]], my(r = x[3]); [-x[1], x[2], m -> my(t = r(m)); if(t < 0, t, (-t) % m), 0]);
xabs(x) = { my(s); if(is_text(x), return(x)); if(exact(x), return(abs(x))); if(long(x), return(if(x[1] < 0, neg(x), x))); [abs(x[1]), x[2]] };

add(a, b) =
{
  my(w = worst(a, b)); if(w, return(w));
  if(exact(a) && exact(b), return(fine(a + b)));
  if(long(a) && long(b), return(add_long(a, b)));
  if(long(b), return(add(b, a)));
  if(long(a) && exact(b),
    if(!b, return(a));
    my(L = a[2], r = a[3], q = denominator(b));
    if(!(L === 0) && low(L[1]) < low(log(abs(b) * 1.)) + 100, return(add_long(a, as_long(b))));
    LEFT = 1; if(!(L === 0), L = [L[1], L[2] + if(exponent(L[1]) > 50, 2.^-(10^15), low(abs(b)) * 2 * exp(-low(L[1])))]);
    return([a[1], L, m -> my(t = r(q * m)); if(t < 0, t, t = (t * q + b * q) % (q * m); if(t % q, -1, (t \ q) % m)), 0]));
  a = wide(a); b = wide(b); w = worst(a, b); if(w, return(w));
  my(y = a[1] + b[1]); ballof(y, a[2] + b[2] + unit(a[1]) + unit(b[1]));
};
\\ A number that is written out, in the form of those that are not: an exact one may be as large as they are.
as_long(x) = if(long(x), x, [sign(x), size_of(x), m -> if(denominator(x) == 1, x % m, -2), 0]);
\\ The logarithm of the size, for which the size itself needs no more precision.
size_of(x) = { my(known = SC, l = xln(xabs(x))); SC = known; l };
\\ The difference of two long numbers of about the same size, when it is a small one: the same by every modulus.
apart(a, b) =
{
  my(c, r = a[3], q = b[3], t, u); if(!FIN, return("op"));
  foreach([10^20, 2^61 - 1, 10^18 + 9, 10^18 + 3, 10^19 + 51], m,
    t = r(m); u = q(m); if(t < 0 || u < 0, return("un"));
    if(m == 10^20, c = centerlift(Mod(t - u, m)), if((t - u - c) % m, return("un"))));
  c;
};
add_long(a, b) =
{
  if(a[2] === 0 || b[2] === 0, return("un"));
  my(D = sub(a[2], b[2]), s = sgn(D), r = a[3], q = b[3], L);
  if(is_text(s) || s === 0, if(a[1] != b[1], return(if(a[1] > 0, apart(a, neg(b)), neg(apart(neg(a), b))))); s = 1);
  if(s < 0, return(add_long(b, a)));
  if(is_text(L = xexp(neg(D))), return("un"));
  L = add(a[2], xln(add(1, if(a[1] == b[1], L, neg(L)))));
  if(is_text(L), "un", [a[1], L, m -> my(t = r(m), u = q(m)); if(t < 0 || u < 0, -2, (t + u) % m), 0]);
};
sub(a, b) = add(a, neg(b));

mul(a, b) =
{
  my(w = worst(a, b)); if(w, return(w));
  if(exact(a) && exact(b), return(fine(a * b)));
  if(a === 0 || b === 0, return(0));
  if(long(a) && long(b),
    my(r = a[3], q = b[3]);
    return([a[1] * b[1], if(a[2] === 0 || b[2] === 0, 0, add(a[2], b[2])), m -> my(t = r(m), u = q(m)); if(t < 0 || u < 0, -2, t * u % m), 0]));
  if(long(b) && exact(a), return(mul(b, a)));
  if(long(a) && exact(b),
    my(r = a[3], p = numerator(b), q = denominator(b));
    return([a[1] * sign(b), if(a[2] === 0, 0, add(a[2], xln(abs(b)))), m -> my(t = r(q * m)); if(t < 0, t, t = t * p % (q * m); if(t % q, -1, (t \ q) % m)), 0]));
  a = wide(a); b = wide(b); w = worst(a, b); if(w, return(w));
  my(y = a[1] * b[1]); ballof(y, low(abs(a[1])) * b[2] + low(abs(b[1])) * a[2] + a[2] * b[2] + unit(y));
};

div(a, b) =
{
  my(w = worst(a, b), s, t); if(w === "ny", return(beside(b, [0]))); if(w, return(w));
  s = sgn(b); if(is_text(s), return(s)); if(s == 0, return("no"));
  if(exact(a) && exact(b), return(fine(a / b)));
  if(a === 0, return(0));
  if(long(a) && exact(b), return(mul(a, 1 / b)));
  if(long(b),
    if(b[2] === 0 || long(a) && a[2] === 0, return("un"));
    my(l, sa = if(long(a), a[1], sgn(a))); if(is_text(sa), return(sa)); if(sa == 0, return(0));
    l = if(long(a), a[2], xln(xabs(a))); if(is_text(l), return(l));
    if(long(a), t = sgn(sub(l, b[2])); if(t === "op" || t === 0, t = apart(xabs(a), xabs(b)); if(t === "op", return(t)); if(t === 0, return(sa * b[1]))));
    l = xexp(sub(l, b[2])); return(if(sa * b[1] < 0, neg(l), l)));
  a = wide(a); b = wide(b); w = worst(a, b); if(w, return(w));
  my(y = a[1] / b[1], m = low(abs(b[1])));
  ballof(y, (low(abs(a[1])) * b[2] + m * a[2]) / (m * (m - b[2])) + unit(y));
};

xexp(x) =
{
  if(is_text(x), return(x)); if(x === 0, return(1));
  x = wide(x); if(is_text(x), return(x));
  if(x[2] > 1/2, return("op")); if(x[1] != 0 && exponent(x[1]) > 58, return("un"));
  my(y = exp(x[1])); ballof(y, 2 * low(y) * x[2] + unit(y));
};
xln(x) =
{
  my(s = sgn(x)); if(is_text(s), return(s)); if(s == 0, return("no")); if(s < 0, return("ny"));
  if(x === 1, return(0)); if(long(x), return(if(x[2] === 0, "un", x[2])));
  x = wide(x); if(x[2] > abs(x[1]) / 2, return("op"));
  my(y = log(x[1])); ballof(y, 2 * x[2] / low(x[1]) + unit(y) + unit(x[1]) / low(x[1]));
};

\\ a^(a number known by its remainders), modulo m: apart for every prime of m, by the order of a
powers_remainder(a, r, m) =
{
  my(f = factor(m), all = List());
  for(i = 1, #f~,
    my(q = f[i, 1]^f[i, 2], t);
    if(a % f[i, 1] == 0, t = Mod(0, q),
      my(o = znorder(Mod(a, q))); t = r(o); if(t < 0, return(-2)); t = Mod(a, q)^t);
    listput(all, t));
  if(#all, lift(chinese(Vec(all))), 0);
};

xpow(a, b) =
{
  my(w = worst(a, b), s, t, r); if(w, return(w));
  s = sgn(a); if(is_text(s), return(s));
  if(s == 0, t = sgn(b); return(if(is_text(t), t, t < 0, "no", t == 0, 1, 0)));
  if(b === 0 || a === 1, return(1));
  if(s < 0,
    if(long(b), t = b[3](2); if(t < 0, return(if(t == -1, "ny", "un"))),
      if(ball(b),
        if(!FIN, return("op"));
        \\ what is no fraction lies 2^-n close only to fractions of n / 2 bits on
        my(n = -exponent(b[2])); r = bestappr(b[1], 2^(n \ 4));
        if(abs(b[1] - r) > 2 * b[2], return(if(abs(b[1] - bestappr(b[1], 2^(2 * n \ 5))) > 2 * b[2], "ny", "un")));
        b = r);
      if(denominator(b) % 2 == 0, return("ny")); t = numerator(b) % 2);
    a = xpow(neg(a), b); return(if(t, neg(a), a)));
  if(exact(a) && numerator(a) == 1 && !ball(b) && if(long(b), b[1] < 0, b < 0), return(xpow(denominator(a), neg(b))));
  if(exact(a) && exact(b),
    my(q = denominator(b), p = numerator(b), e = 1);
    if(q == 1, r = a, e = q < 10^5 && ispower(a, q, &r));
    if(e,
      if((exponent(numerator(r)) + exponent(denominator(r)) + 1) * abs(p) <= LONG / if(type(r) == "t_INT" || numerator(r) == 1, 1, 10), return(fine(r^p)));
      if(type(r) == "t_INT" && p > 0, return([1, mul(p, xln(r)), m -> lift(Mod(r, m)^p), 0]))));
  if(type(a) == "t_INT" && long(b) && b[1] > 0,
    r = b[3]; if(r(1) < 0, return("un"));
    t = wide(b); t = if(is_text(t), 0, mul(t, xln(a)));
    return([1, t, m -> powers_remainder(a, r, m), 0]));
  if(long(a),
    if(a[2] === 0, return("un"));
    r = a[3];
    if(type(b) == "t_INT" && b > 0, return([1, mul(a[2], b), m -> my(t = r(m)); if(t < 0, -2, lift(Mod(t, m)^b)), 0]));
    if(exact(b) && b > 0, return([1, mul(a[2], b), m -> -2, 0])));
  xexp(mul(b, xln(a)));
};
xroot(n, x) = { my(w = worst(n, x)); if(w === "ny", return(beside(n, [0]))); if(w, return(w)); xpow(x, div(1, n)) };
xlog(b, x) =
{
  my(w = worst(b, x), s, t, o); if(w === "ny", return(if(is_text(b), beside(x, [0]), beside(b, [0, 1])))); if(w, return(w));
  s = sgn(b); t = sgn(x); w = worst(s, t); if(w, return(w));
  if(s == 0 || t == 0, return("no"));
  if(s > 0, o = sgn(sub(b, 1)); if(is_text(o), return(o)); if(o == 0, return("no")));
  if(s < 0 || t < 0, "ny", div(xln(x), xln(b)));
};

\\ f(x) for an f that is x(1 + O(x^2)): beyond some 13000 bits sinh and atanh lose twice as many bits as x is small, and do not say so
odd(f, x) =
{
  my(small = max(0, -exponent(x))); if(x == 0 || 2 * small > BP + 8, return(x));
  my(b = BP + 64 + 2 * small); localbitprec(b); bitprecision(f(bitprecision(x, b)), BP);
};
\\ f of a value, when f never grows faster than its argument
gentle(f, x) = { if(is_text(x), return(x)); if(x === 0, return(0)); x = wide(x); if(is_text(x), return(x)); my(y = f(x[1])); ballof(y, x[2] + unit(y) + unit(x[1])) };
angle(x) = { if(is_text(x), return(x)); if(long(x), return("un")); x = wide(x); if(x[2] > 1/16, "op", x) };
xsin(x) = if(x === 0, 0, x = angle(x); if(is_text(x), x, my(y = sin(x[1])); ballof(y, x[2] + unit(y) + unit(x[1]))));
xcos(x) = if(x === 0, 1, x = angle(x); if(is_text(x), x, my(y = cos(x[1])); ballof(y, x[2] + unit(y) + unit(x[1]))));
xtan(x) = div(xsin(x), xcos(x));
xcot(x) = div(xcos(x), xsin(x));
xsec(x) = div(1, xcos(x));
xcsc(x) = div(1, xsin(x));
xsinh(x) =
{
  if(is_text(x), return(x)); if(x === 0, return(0)); if(long(x), return("un"));
  x = wide(x); if(x[2] > 1/4, return("op")); if(x[1] != 0 && exponent(x[1]) > 58, return("un"));
  my(y = odd(sinh, x[1])); ballof(y, 2 * (1 + low(abs(y))) * x[2] + unit(y));
};
xcosh(x) =
{
  if(is_text(x), return(x)); if(x === 0, return(1)); if(long(x), return("un"));
  x = wide(x); if(x[2] > 1/4, return("op")); if(x[1] != 0 && exponent(x[1]) > 58, return("un"));
  my(y = cosh(x[1])); ballof(y, 2 * low(y) * x[2] + unit(y));
};
\\ as close to 1 as e^(-2x) is to 0
xtanh(x) = { if(is_text(x), return(x)); if(x === 0, return(0)); if(long(x), return("un")); x = wide(x);
  SC = max(SC, if(exponent(x[1]) > 40, 2^40, ceil(3 * abs(low(x[1]))))); if(abs(x[1]) - x[2] > BP, [sign(x[1]) * 1., unit(1.)], gentle(u -> odd(tanh, u), x)) };
xatan(x) = { if(!is_text(x) && x, my(y = wide(x)); if(!is_text(y) && exponent(y[1]) > 4 * BP && y[2] < abs(y[1]) / 2, SC = max(SC, exponent(y[1])); return([sign(y[1]) * Pi / 2, 2 * unit(1.)]))); gentle(u -> odd(atan, u), x) };
xasinh(x) = gentle(u -> odd(asinh, u), x);
beside_one(x) = { my(h = sgn(sub(1, x)), l = sgn(add(1, x)), w = worst(h, l)); if(w, w, h < 0 || l < 0, "ny", h == 0, 1, l == 0, -1, 0) };
xasin(x) =
{
  my(b = beside_one(x), t); if(is_text(b), return(b)); if(b, return(mul(b, div(pi(), 2)))); if(x === 0, return(0));
  x = wide(x); t = low(1 - abs(x[1])) - x[2] - 2 * unit(1.); if(t <= 0, return("op"));
  my(y = odd(asin, x[1])); ballof(y, 2 * (x[2] + unit(x[1])) / sqrt(t) + unit(y));
};
xacos(x) =
{
  my(b = beside_one(x), t); if(is_text(b), return(b)); if(b, return(if(b > 0, 0, pi())));
  x = wide(x); t = low(1 - abs(x[1])) - x[2] - 2 * unit(1.); if(t <= 0, return("op"));
  my(y = acos(x[1])); ballof(y, 2 * (x[2] + unit(x[1])) / sqrt(t) + unit(y));
};
xatanh(x) =
{
  my(b = beside_one(x), t); if(is_text(b), return(b)); if(b, return("no")); if(x === 0, return(0));
  x = wide(x); t = low(1 - abs(x[1])) - x[2] - 2 * unit(1.); if(t <= 0, return("op"));
  my(y = odd(atanh, x[1])); ballof(y, 2 * (x[2] + unit(x[1])) / t + unit(y));
};
xacosh(x) =
{
  my(s = sgn(sub(x, 1)), t); if(is_text(s), return(s)); if(s < 0, return("ny")); if(s == 0, return(0));
  x = wide(x); if(is_text(x), return(x)); t = low(x[1] - 1) - x[2] - 2 * unit(x[1]); if(t <= 0, return("op"));
  my(y = acosh(x[1])); ballof(y, 2 * (x[2] + unit(x[1])) / sqrt(t) + unit(y));
};
pi() = ballof(Pi, unit(Pi));

fact(x) =
{
  my(n, s); if(is_text(x), return(x)); if(long(x), return("un"));
  if(ball(x), if(exponent(x[1]) > BP - 10, return("op")); n = round(x[1]); s = sgn(sub(x, n)); if(is_text(s), return(s)); if(s, return("ny")); x = n);
  if(type(x) != "t_INT", return("ny")); if(x < 0, return("no")); if(x <= 210000, return(x!));
  my(y = lngamma(x + 1.));
  [1, ballof(y, unit(y) * exponent(x)), m -> my(f = factor(m)); for(i = 1, #f~, if((x - sumdigits(x, f[i, 1])) / (f[i, 1] - 1) < f[i, 2], return(-2))); 0, 0];
};

xmod(a, b) =
{
  my(w = worst(a, b), s, q, r); if(w === "ny", return(beside(b, [0]))); if(w, return(w));
  s = sgn(b); if(is_text(s), return(s)); if(s == 0, return("no"));
  if(exact(a) && exact(b), return(a - b * floor(a / b)));
  if(long(b), return("un"));
  if(long(a),
    if(!exact(b), return("un"));
    r = mul(a, denominator(b))[3](abs(numerator(b))); if(r < 0, return("un"));
    r = r / denominator(b); return(if(b < 0 && r, r + b, r)));
  q = div(a, b); if(is_text(q), return(q)); if(q === 0, return(0));
  if(q[2] < 1/2 && (q[1] == 0 || exponent(q[1]) < BP - 10),
    my(l = floor(q[1] - q[2]), h = floor(q[1] + q[2]));
    if(l == h, return(sub(a, mul(b, l))));
    if(h == l + 1 && sgn(sub(q, h)) === 0, return(0)));
  "op";
};
pct(x) = div(x, 100);
deg(x) = div(mul(x, pi()), 180);
more(a, b) = add(a, div(mul(a, b), 100));
less(a, b) = sub(a, div(mul(a, b), 100));

\\ The sign of a - b where at least one is long.
order_of_long(a, b) =
{
  my(s = sgn(a), u = sgn(b), t); if(is_text(s), return(s)); if(is_text(u), return(u));
  if(s != u, return(sign(s - u)));
  if(long(a) && a[2] === 0 || long(b) && b[2] === 0, return("un"));
  t = sgn(sub(size_of(a), size_of(b))); if(!is_text(t) && t != 0, return(t * s));
  if(ball(a) || ball(b), return(if(FIN, "un", "op")));
  t = apart(as_long(a), as_long(b)); if(is_text(t), t, sign(t));
};
\\ Statements: s is one of 1 =, 2 ≠, 3 <, 4 ≤, 5 >, 6 ≥
rel(s, a, b) =
{
  my(w = worst(a, b), t); if(w, return(w));
  t = if(long(a) || long(b), order_of_long(a, b), sgn(sub(a, b)));
  if(is_text(t), return(t));
  if([t == 0, t != 0, t < 0, t <= 0, t > 0, t >= 0][s], "true", "false");
};

\\ floor(|x| 10^k), and whether that is all
cut(x, k) =
{
  if(exact(x), x = abs(x) * 10^k; return([floor(x), type(x) == "t_INT"]));
  my(y = abs(x[1]) * 10^k, d = x[2] * low(10^k), l, h); d += unit(y);
  if(y != 0 && exponent(y) > bitprecision(y) - 8, return("op"));
  if(d > 1/2, return("op"));
  l = floor(y - d); h = floor(y + d); if(l == h && y - d > l, return([l, 0]));
  if(FIN && h - l <= 1 && sgn(sub(xabs(x), h / 10^k)) === 0, [h, 1], "op");
};
tenth_power(x) =
{
  my(s = sgn(sub(xabs(x), 1 / 10^12)), l, e, t); if(is_text(s), return(s)); if(s >= 0, return(0));
  l = div(xln(xabs(x)), xln(10)); if(is_text(l), return(l)); l = wide(l);
  e = floor(l[1] - l[2]); if(e == floor(l[1] + l[2]), return(e));
  if(e < -30000, return("op"));
  t = sgn(sub(xabs(x), 10^(e + 1))); if(is_text(t), t, t >= 0, e + 1, e);
};
beginning(x) =
{
  my(l = x[2], a, b, n, t); if(l === 0, return(["", ""]));
  l = div(l, xln(10)); if(is_text(l), return(l)); l = wide(l); if(exponent(l[1]) > BP - 80, return(if(exponent(l[1]) > 400, ["", ""], "op")));
  a = floor(l[1] - l[2]); b = floor(l[1] + l[2]);
  if(a != b, return(if(FIN, ["", ""], "op")));
  n = xexp(mul(sub(l, a - 19), xln(10))); if(is_text(n), return(n)); t = cut(n, 0);
  if(is_text(t), return(if(FIN, [a + 1, ""], t)));
  \\ no logarithm tells 2*10^N - 1 from 2*10^N, but remainders do
  if(t[2], foreach([2^61 - 1, 10^18 + 9, 10^18 + 3], m, if((x[1] * x[3](m) - t[1] * lift(Mod(10, m)^(a - 19))) % m, return([a + 1, ""]))));
  [a + 1, t[1]];
};
show(x, D) =
{
  my(s, e = 0, c, r); if(is_text(x), return(x));
  if(long(x),
    r = x[3](10^20); if(r == -2, return("un")); if(r == -1, return("long")); if(x[1] < 0, r = (-r) % 10^20);
    c = beginning(x); return(if(is_text(c), c, Str("huge|", x[1], "|", r, "|", c[1], "|", c[2]))));
  s = sgn(x); if(is_text(s), return(s)); if(s == 0, return("number|0|1|0|0"));
  if(ball(x) && exponent(x[1]) > 3330000, return("maybe"));
  e = tenth_power(x); if(is_text(e), return(e));
  if(e < -10000 && ball(x), x = xexp(sub(xln(xabs(x)), mul(e, xln(10)))); if(is_text(x), return(x)); c = cut(x, D), c = cut(x, D - e));
  if(is_text(c), c, Str("number|", s, "|", c[2], "|", e, "|", c[1]));
};

\\ f, a function without arguments, at growing precision until it is settled
settle(f, D) =
{
  my(start = (D * 333) \ 100 + 90, r, s = 0); FIN = 0;
  foreach([start, 3 * start, 9 * start], p,
    BP = p; SC = 0; LEFT = 0; localbitprec(p); r = f(); if(!(r === "op"), return(r)); s = max(s, SC));
  while(1,
    if(s > WIDE, return("un"));
    FIN = 1; BP = max(9 * start, 2 * ZB) + 8 * s; ZLIM = ZB + 4 * s; SC = 0; LEFT = 0; localbitprec(BP); r = f();
    if(r === "op", return("un")); if(SC <= s, return(r)); s = SC);
};
Q(id, D, f) = { my(r = iferr(alarm(20, settle(() -> show(f(), D), D)), E, Str("un|", errname(E)))); if(type(r) != "t_STR", r = "un|late"); print(id, "|", r) };
