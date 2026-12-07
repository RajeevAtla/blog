---
layout: post
title: "A Nice(ish) Eigenvalue Problem"
categories: misc
comments: true
---

So I came across a problem when I was doing some EM that I want to share with you today.

## Problem (BAUPC 1997)

Consider a region of space in which there is a magnetic field $arrow(B) = B arrow(hat(z))$. A particle of charge $q$ and mass $m$ is given an initial velocity $arrow(v)_0 = v_0 arrow(hat(y))$.
Find the final position of the particle if it is also subject to a damping force $arrow(F) = - alpha arrow(v)$.

## My Solution

First off, a disclaimer: this won't be the most elegant solution, but the most mathematically satisfying one. As always, there are multiple ways to do this problem. The most efficient way is to guess some sinusoidal motion with damping, and solving for the frequencies and coeffiecients.

Let's start by finding the magnetic force. Denote the velocity vector by $arrow(v) = v_x arrow(hat(x)) + v_y arrow(hat(y)) + v_z arrow(hat(z))$. Magnetic force is given by $arrow(F) = q arrow(v) times arrow(B)$.
Evaulating the cross products, or using the right hand rule, we can see that the force in the $arrow(hat(z))$-direction vanishes.
Therefore, we only need to consider the x and y-directions in order to use Newton's Second Law. We can't use conservation of energy here because both the magnetic force is perpendicular to the velocity, resulting in 0 work being done by it. Moreover, both forces are nonconservative.

Using Newton's Second Law in the x-direction,

$$
dot(v_x) = frac(q B, m) v_y - alpha / m v_x
$$

and in the y-direction,

$$
dot(v_y) = - frac(q B, m) v_x - alpha / m v_y
$$

This is a system of differential equations, so we use the method of normal modes, arising from linear algebra. We start by guessing a solution in the form of

$$
arrow(v) = vec(A_1, A_2, ) e^(lambda t)
$$

Subsituting, we find the following matrix equation:

$$
mat(delim: "(", lambda + alpha / m, - frac(q B, m); frac(q B, m), lambda + alpha / m; #none) vec(A_1, A_2, ) = vec(0, 0, )
$$

In order to have nontrivial values for $A_1$ and $A_2$, we require that the left matrix be non-invertible.
One way it can be non-invertible is if the determinant is 0. Setting it equal to $0$ and solving, we find two solutions, which are the eigenvalues of the matrix, which we denote $lambda_1$ and $lambda_2$.

$$
lambda_1 = - alpha / m + i frac(q B, m)
$$

$$
lambda_2 = - alpha / m - i frac(q B, m)
$$

The eigenvectors can be found by substituting the eigenvalues into the matrix and using Gaussian elimination to solve for $A_1$ and $A_2$. Let the respective eigenvectors be $arrow(e)_1$ and $arrow(e)_2$.

$$
arrow(e)_1 = vec(- i, 1, )
$$

$$
arrow(e)_2 = vec(i, 1, )
$$

Now is the fun (acquired taste ¯\_(ツ)_/¯) part.
Using the eigenvalues and eigenvectors we solved for, we can say that the general solution for the velocity will be in the form

$$
arrow(v) \( t \) = C_1 vec(- i, 1, ) e^((- alpha / m + i frac(q B, m)) t) + C_2 vec(i, 1, ) e^((- alpha / m - i frac(q B, m)) t)
$$

We can solve for the initial conditions to find that

$$
arrow(v) \( t \) = v_0 e^(- alpha / m t) vec(sin (frac(q B, m) t), cos (frac(q B, m) t), )
$$

To find the displacement from the origin, we integrate (to avoid integrating by parts, convert both components into complex exponentials) this vector with respect to time, and find

$$
arrow(r) = frac(m^2 v_0, alpha^2 + q^2 B^2) vec(frac(q B, m) - alpha / m e^(- alpha / m t) sin (frac(q B, m) t) - frac(q B, m) e^(- alpha / m t) cos (frac(q B, m) t), alpha / m - alpha / m e^(- alpha / m t) cos (frac(q B, m) t) + frac(q B, m) e^(- alpha / m t) sin (frac(q B, m) t))
$$

We graph this using Asymptote (because we can).

![Diagram 3](/assets/images/diagram3.png "Diagram 3")

We see that the final position of the particle is at

$$
\( x \, y \) = frac(v_0, (alpha / m)^2 + (frac(q B, m))^2) (frac(q B, m) \, alpha / m)
$$
