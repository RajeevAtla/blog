---
layout: post
title: "On Symmetry"
categories: misc
comments: true
---

Apparently symmetry really helps in physics problems. I was too close-minded to realize this lol.
Sometimes it stares at you like ( ͡°( ͡° ͜ʖ( ͡° ͜ʖ ͡°)ʖ ͡°) ͡°), and sometimes its more discreet like ┬┴┬┴┤(･_├┬┴┬┴.
Sometimes, its more dependent on your own training materials.
For example, consider this problem:

(I used MathJax to make the $upright("LaTeX")$)

## Problem Statement

A point charge of $q$ is placed a distance $1 / 2 a$ above the geometrical center of a square of charge of uniform surface charge density $sigma$ and side length $a$. Find the force on the point charge by the square.

## My Original Solution

I encountered this problem after a bunch of problems that just used integration as their primary method of solution.
That's my one and only excuse for not seeing the symmetry trick immediately.
We begin by assigning coordinates across the square.
Let the center of the square lie at the origin and let the square lie in the $x y$ -plane.
Consider an area element $d A = d x thin d y$ located at $\( x \, y \, 0 \)$.

![Diagram 1](/assets/images/diag1/diag1.png "Diagram 1")

(Produced using Asymptote)

The total charge on this element, since the surface charge density is uniform, is $sigma thin d x thin d y$.
The distance from this element to the point charge is $sqrt(x^2 + y^2 + (a / 2)^2)$.
By Couloumb's Law, the force on the point charge due to this area element is

$$
d F = frac(sigma q, 4 pi epsilon.alt_0) frac(d x thin d y, x^2 + y^2 + (a / 2)^2)
$$

However, we can't just integrate this, but have to account for directions. We can see that the forces proportional to $hat(x)$ and $hat(y)$ both vanish, leaving only the force in the $hat(z)$ direction.

To find $d F_z$, we multiply $d F$ by $sin theta$. From the diagram, we know that

$$
sin theta = frac(a, 2 sqrt(x^2 + y^2 + (a / 2)^2))
$$

Therefore,

$$
d F_z = d F thin sin theta = (frac(sigma q, 4 pi epsilon.alt_0) frac(d x thin d y, x^2 + y^2 + (a / 2)^2)) (frac(a, 2 sqrt(x^2 + y^2 + (a / 2)^2))) = frac(sigma q a, 8 pi epsilon.alt_0) frac(d x thin d y, (x^2 + y^2 + (a / 2)^2)^(3 / 2))
$$

We now have to evaluate this integral, which may or may not be nasty. I personally like doing these kinds of integrals because I like trigonometry, but I know for a fact that this is an acquired taste, so feel free to skip to the next section if you don't want to see the mess this will become.

$$
F_z = frac(sigma q a, 8 pi epsilon.alt_0) integral_(- a \/ 2)^(a \/ 2) integral_(- a \/ 2)^(a \/ 2) frac(d x thin d y, (x^2 + y^2 + (a / 2)^2)^(3 / 2))
$$

Instead of being normal people and plugging this into Mathematica or Wolfram Alpha, we are going to evaluate this monstrosity the old-fashioned way, by using trig substitutions (mainly because I'm bored and have no homework lol). We'll evaluate the x-part first.
Define $r^2 = y^2 + (a / 2)^2$  We can write the x-part of the integral as

$$
integral frac(d x, (x^2 + y^2 + (a / 2)^2)^(3 / 2)) = integral frac(d x, (x^2 + r^2)^(3 / 2))
$$

Let's use the standard substitution $x = r tan phi.alt$. Then, $d x = r sec^2 phi.alt thin d phi.alt$, so we rewrite this as

$$
integral frac(r sec^2 phi.alt, r^3 sec^3 phi.alt) d phi.alt = 1 / r^2 integral cos phi.alt thin d phi.alt = 1 / r^2 sin phi.alt + C
$$

But $sin phi.alt = 1 / sqrt(1 + cot^2 phi.alt) = x / sqrt(x^2 + r^2) = x / sqrt(x^2 + y^2 + (a / 2)^2)$, so

$$
integral_(- a / 2)^(a / 2) frac(d x, (x^2 + y^2 + (a / 2)^2)^(3 / 2)) = frac(x, (y^2 + (a / 2)^2) sqrt(x^2 + y^2 + (a / 2)^2)) #scale(x: 240%, y: 240%)[\|]_(- a \/ 2)^(a \/ 2)
$$

Evaulating, we find

$$
integral_(- a / 2)^(a / 2) frac(d x, (x^2 + y^2 + (a / 2)^2)^(3 / 2)) = frac(a, (y^2 + (a / 2)^2) sqrt(y^2 + a^2 / 2))
$$

Putting the result for this integral back into the original equation for the force,

$$
F_z = frac(sigma q a^2, 8 pi epsilon.alt_0) integral_(- a \/ 2)^(a \/ 2) frac(d y, (y^2 + (a / 2)^2) sqrt(y^2 + 2 (a / 2)^2))
$$

We make the substitution $y = sqrt(2) / 2 a tan phi.alt$.
This implies that $y^2 = 1 / 2 a^2 tan^2 phi.alt$ and $d y = sqrt(2) / 2 a sec^2 phi.alt thin d phi.alt$.

$$
integral frac(d y, (y^2 + (a / 2)^2) sqrt(y^2 + a^2 / 2)) = 4 / a^2 integral frac(sec phi.alt, 2 tan^2 phi.alt + 1)
$$

Normally, I'd give up and resort to Wolfram Alpha here, but notice what happens when you multiply the integrand by $cos^2 phi.alt$. The result is

$$
4 / a^2 integral frac(cos phi.alt, 1 + sin^2 phi.alt) d phi.alt
$$

The rest of the integral is actually quite easy. Let $u = sin phi.alt$, so $d u = cos phi.alt thin d phi.alt$. Then,

$$
4 / a^2 integral frac(d u, 1 + u^2) = 4 / a^2 tan^(- 1) u = 4 / a^2 tan^(- 1) \( sin phi.alt \)
$$

Recall that $sin phi.alt = frac(tan phi.alt, sqrt(1 + tan^2 phi.alt)) = y sqrt(frac(2, a^2 + 2 y^2))$. Finally,

$$
integral frac(d y, (y^2 + (a / 2)^2) sqrt(y^2 + a^2 / 2)) = 4 / a^2 tan^(- 1) (y sqrt(frac(2, a^2 + 2 y^2)))
$$

Taking the limits, we see that

$$
integral_(- a / 2)^(a / 2) frac(d y, (y^2 + (a / 2)^2) sqrt(y^2 + a^2 / 2)) = 4 / a^2 (tan^(- 1) (sqrt(3) / 3) - tan^(- 1) (- sqrt(3) / 3)) = frac(4 pi, 3 a^2)
$$

Finally, we can see that the force is

$$
F_z = frac(sigma q a^2, 8 pi epsilon.alt_0) integral_(- a \/ 2)^(a \/ 2) frac(d y, (y^2 + (a / 2)^2) sqrt(y^2 + 2 (a / 2)^2)) = frac(sigma q, 6 epsilon.alt_0)
$$

## The Solution I Found 2 Minutes Later :')

The force on the point charge by the square is equal to the force on the square by the point charge by Newton's Third Law, so we can compute

$$
F = integral d F = integral E thin d Q = sigma integral E thin d A
$$

The integral here is easy! It's just the flux. Normally, we would have used a big integral like above, but we can consider the following: let the square be part of a larger cube of side length $a$, so that the charge is at the center of the cube. See the diagram below:

![Diagram 2](/assets/images/diag2/diag2.png "Diagram 2")

The flux through the whole cube must be $q / epsilon.alt_0$.
The flux through each side must be the same *by symmetry* and *this* is the crucial step, as we couldn't solve the problem without doing the integrals above.

Since there are 6 sides in a cube (*duh*), the flux through a side is $frac(q, 6 epsilon.alt_0)$, we can conclude that

$$
F = frac(sigma q, 6 epsilon.alt_0)
$$
