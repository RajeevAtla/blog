---
layout: post
title: "Another, Another One"
categories: misc
comments: true
---

Let's keep our pattern of posting Princeton's Graduate Qualifier exams.
Today, we'll do [J09M.1](https://phy.princeton.edu/sites/physics/files/graduate-program/prelims/PrelimJ09.pdf), which is entitled "Coupled Pendula" because its literally solving the system where two pendula are coupled together with a spring at their midpoints.

## Solution

Since this problem has two degrees of freedom: $theta_1$ and $theta_2$, we are compelled to use Lagrangian mechanics because a Newtonian analysis would be very time and space intensive.
We start by finding the potential energy.
Let $U_1$ and $U_2$ be the potential energy for each pendulum and let $U_12$ be the potential energy of the spring.
It's easy to see that

$$
U_i = m g ell (1 - cos theta_i) approx 1 / 2 m g ell theta_i^2
$$

To find the energy of the spring, we must first find the length of the spring when it is stretched.
Let $d$ be the distance between the vertices of each pendulum.
Using some right-angle trigonometry, we can easily see that the length of the spring is

$$
sqrt((d + ell / 2 (sin theta_2 - sin theta_1))^2 + (ell / 2 (cos theta_2 - cos theta_1)))
$$

Using the first order expansions for sine and cosine, since $theta_i$ are assumed to be small, the length is approximately

$$
d + ell / 2 (theta_2 - theta_1)
$$

We don't really care about $d$, since we want to find the *excess* length of the spring, i.e. we can subtract away the $d$ to find

$$
ell / 2 (theta_2 - theta_1)
$$

We can now see that

$$
U_12 = 1 / 2 k (ell / 2 (theta_1 - theta_2))^2 = 1 / 8 k ell^2 (theta_1 - theta_2)^2
$$

Finally, the total potential energy is

$$
U = (1 / 2 m g ell + 1 / 8 k ell^2) (theta_1^2 + theta_2^2) - 1 / 4 k ell^2 theta_1 theta_2
$$

Next, we need to find the kinetic energy.
A well known fact for a pendulum is that $K_i = 1 / 2 m ell^2 dot(theta)_i^2$.
Therefore,

$$
K = 1 / 2 m ell^2 (dot(theta)_1^2 + dot(theta)_2^2)
$$

Finally, the Lagrangian is
$$
cal(L) = 1 / 2 m ell^2 (dot(theta)_1^2 + dot(theta)_2^2) - (1 / 2 m g ell + 1 / 8 k ell^2) (theta_1^2 + theta_2^2) + 1 / 4 k ell^2 theta_1 theta_2
$$

Whooo! That's long!
Next, we use the Euler-Lagrange equations.
Since there aren't any nonconservative forces acting on the system, there are no constraint forces, so the Euler-Lagrange equations are simply

$$
frac(partial cal(L), partial theta_i) = frac(d, d t) frac(partial cal(L), partial dot(theta_i))
$$

Evaulating for $i = 1 \, 2$, we have the following matrix equation

$$
vec(dot.double(theta_1) dot.double(theta_2)) = mat(delim: "(", - (g / ell + frac(k, 4 m)), frac(k, 4 m); frac(k, 4 m), - (g / ell + frac(k, 4 m)); #none) vec(theta_1, theta_2, )
$$

Congratulations! We've successfully turned this problem into an eigenvalue problem.
This means that we can finish this problem off using some help from linear algebra.
We can find the eigenfrequencies of the middle matrix using a determinant, and can find

$$
omega_1 = - g / ell - frac(k, 2 m)
$$

$$
omega_2 = - g / ell
$$

Intuitively, we can see that $omega_1$ corresponds to the pendula oscillating in directions opposite to each other.
Similarly, $omega_2$ corresponds to the pendula oscillating with each other, cancelling out the effect of the spring because its length doesn't change.
We can therefore write the corresponding eigenvectors of the matrix as

$$
nu_1 = vec(1 - 1)
$$

$$
nu_2 = vec(1 1)
$$

Finally, we can put together an expression for $theta_i$ using the constants $A$ and $B$.

$$
vec(theta_1 \( t \), theta_2 \( t \), ) = A vec(1, - 1, ) e^(- i (g / ell + frac(k, 2 m)) t) + B vec(1, 1, ) e^(- i g / ell t)
$$

Finally, we are given the initial conditions $theta_1 \( t \) = 0$, $theta_2 \( t \) = theta_0$, and $dot(theta)_1 = dot(theta)_2 = 0$.
Substituting and solving for $A$ and $B$, we find that

$$
A = - B = 1 / 2 theta_0
$$

Substituting back into the original equation,

$$
vec(theta_1 \( t \), theta_2 \( t \), ) = 1 / 2 theta_0 vec(1, - 1, ) e^(- i (g / ell + frac(k, 2 m)) t) - 1 / 2 theta_0 vec(1, 1, ) e^(- i g / ell t)
$$

And we are done!
