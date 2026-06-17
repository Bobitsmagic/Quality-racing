#let lq(x) = $abs(abs(#x))^2$

$
  integral_(-d)^(d) integral_(-d)^d x^2 + y^2 d x d y &= integral_(-d)^(d) 1/3 x^3 + y^2 x |_(-d)^d d y \
  &= integral_(-d)^(d) 2 (1 / 3 d^3 + y^2 d)  d y \
  &= 2 (1 / 3 d^3 y + 1 / 3 y^3 d) |_(-d)^d \
  &= 4 1/3 (d^3 d + d^3 d) \
  &= 8/3 d^4 \
  &= 1/6 s^4
$

$
  s^2 = pi r^2 \
  r = sqrt(s^2 / pi)  \
  1 / 2 dot s^4 / pi approx 1 / 6 s^4
$

== Circle ray intersection

$
  "ray"(t) = arrow(o) + t  arrow(d) \
  
  // abs(abs(arrow(o) + t  arrow(d) - arrow(c)))^2 = r^2 \
  (o_x + t d_x)^2 + (o_y + t d_y)^2 = r^2 \
  o_x^2 + 2 o_x t d_x + t^2 d_x^2 + o_y^2 + 2 o_y t d_y + t^2 d_y^2 = r^2 \
  t^2 (d_x^2 + d_y^2) + 2 t (o_x d_x + o_y d_y) + (o_x^2 + o_y^2 - r^2) = 0 \
  t^2 + t (2 (arrow(o) dot arrow(d))) / lq(d) + (lq(arrow(o)) - r^2) / lq(d) = 0 \
  //pq formular
  t = -((arrow(o) dot arrow(d))) / lq(d) plus.minus sqrt((((arrow(o) dot arrow(d))) / lq(d))^2 - (lq(arrow(o)) - r^2) / lq(d))\
$

== Max speed for prev checkpoint

$
  a &:= 15 m/s^2 \
  d &:= "distance between checkpoints"\
  v_0 &:= "initial speed"\
  v_1 &:= "target speed"\

  f(t) &= v_1 t + a t^2 "moved distance after" t "seconds"\
  f^(-1)(w) &= (-v_1 plus.minus sqrt(v_1^2 + 4 a w)) / (2 a) "time to drive" w "m" \
  "max prev speed" &= v_1 + a f^(-1)(d)
$

== Cubic interpolation

#link("https://en.wikipedia.org/wiki/Cubic_Hermite_spline#Interpolation_on_a_single_interval")