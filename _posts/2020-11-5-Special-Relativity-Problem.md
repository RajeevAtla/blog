---
layout: post
title: "Rotating Special Relativity"
categories: misc
comments: true
---

When in the course of doing physics problems (man, I should *really* stop listening to Hamilton), you find yourself at the intersection of what seems to be two different fields.
For example, consider the following problem, at the intersection of special relativity and oribital mechanics.

## Problem

Superman loves playing with his yo-yo.
Model the yo-yo as a particle of mass $m$.
Superman spins it in a circular orbit of radius $r$ and at a angular velocity $omega$.
Superman, being Superman, can spin the yo-yo at relativistic speeds.
He wants you to find the magnitude of the force he has to exert to spin his yo-yo.

## Solution

We assume that Superman's hand is at the origin in the xy-plane and that the yo-yo spins in the xy-plane only.
The main idea here is to use the standard method of dealing with rotating motion, but using the *proper velocity* instead of simply using the *velocity*.
The proper velocity $arrow(u)$ is, letting $tau$ be the proper time and $arrow(x)$ the 4-position.

$$
arrow(u) = frac(d arrow(x), d tau) = vec(c frac(d t, d tau), frac(d x, d tau), frac(d y, d tau), frac(d z, d tau), ) = gamma vec(c, arrow(v), )
$$

Here $arrow(v)$ is a 3-vector.
The components of $arrow(v)$ are easily found, as we can just use basic kinematics and geometry.

$$
arrow(v) = vec(frac(d x, d t), frac(d y, d t), frac(d z, d t), ) = vec(frac(d, d t) (r sin omega t), frac(d, d t) (- r cos omega t), frac(d, d t) (z_0), )
$$

Here, $z_0$ is a constant representative of the height of Superman's hand, so the last component of the vector is zero.
The first two components are fairly easy to evaluate.

$$
arrow(v) = vec(omega r cos omega t, omega r sin omega t, 0, )
$$

Therefore, the magnitude of $arrow(v)$

$$
lr(|arrow(v)|) = omega r
$$

This makes sense.
Now we can write the proper velocity.

$$
arrow(u) = gamma vec(0, omega r cos omega t, omega r sin omega t, 0, ) = frac(omega r, sqrt(1 - frac(omega^2 r^2, c^2))) vec(0, cos omega t, sin omega t, 0, )
$$

Now, we recall that force is the time derivative of the the momentum, so it makes sense for us to find that first.
However, we need the 4-momentum, not the normal momentum.
But that's simple to find, since we have the proper velocity and can simply multiply by mass.

$$
arrow(P) = frac(m omega r, sqrt(1 - frac(omega^2 r^2, c^2))) vec(0, cos omega t, sin omega t, 0, )
$$

As we recalled earlier, force is the derivative of momentum.
We can simply do this to find

$$
arrow(f) = frac(d arrow(P), d t) = frac(m omega^2 r, sqrt(1 - frac(omega^2 r^2, c^2))) vec(0, cos omega t, sin omega t, 0, )
$$

Taking the magnitude,

<div class="boxed-equation">

$$
lr(|arrow(f)|) = frac(m omega^2 r, sqrt(1 - frac(omega^2 r^2, c^2)))
$$

</div>
