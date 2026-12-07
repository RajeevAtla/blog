---
layout: post
title: "An Interesting Kinematics Problem"
categories: misc
comments: true
---

I was reviewing kinematics (for fun, of course) because its my favorite physics topic because of its extreme relevance to the real world.
After all, who hasn't dropped something or pushed something off a table.
I was grinding some problems and came across a really interesting one.

## Problem

A rabbit begins at the origin and a fox begins at (0, -a).
At $t = 0$, the rabbit begins moving with velocity $bold(v)_r = v bold(hat(x))$.
Simultaneously, the fox begins running directly after the rabbit with speed $v$.
Find the distance betwen the animals after a long time.

## Diagram

It's important to make a diagram in these kinds of problems, as you can easily get lost in the coordinates, directions, etc.
We  draw a diagram using Asymptote, mostly because it looks really nice.
This diagram shows the system at some point in time $t$.

![Diagram 5](/assets/images/diagram5.png "Diagram 5")

We also need to do some geometry (see next section).
Let $O$ be the origin.
Let $A$ be the position of the fox.
Let $B$ be the position of the rabbit.
Let $C$ be the intersection of the velocity vectors when extended outwards (this isn't really physically relevant, but we use it later).
Let $D$ be the interesection of the horizontal and vertical components of the fox's velocity (also not physically relevant, but we also use it later).

## Some Geometry

We start with some angle-chasing.
Let $angle A B C equiv theta$.
By definition of components, $overline(D B) perp overline(A D)$, so $angle A B D = theta - pi / 2$.
By complementary angles, $angle B A D = pi / 2 - angle A B D = pi - theta$.
Let $r equiv overline(A B)$ and $x equiv overline(A D)$.

## Critical Lemma

We seek to show that throughout the motion, $r + x$ is conserved.

Consider the frame of the rabbit.
In this frame, the fox's horizontal velocity is $v cos theta$.
Therefore,

$$
frac(d x, d t) = v cos theta - v
$$

Now consider the frame of the fox.
In this frame, the rabbit is running away at speed $- v cos theta$, so

$$
frac(d r, d t) = v - v cos theta
$$

Adding the two, we see that
$frac(d, d t) (r + x) = 0$

Implying that the quantity is conserved.

## Solution

Initially, $r + x = a$. After a time $t gt.double a / v$ has passed, there is effectively no vertical distance, so $r = x = a / 2$.

Notice that we used a conservation law here. Usually, we would have used a standard conservation law, like conservation of energy or momentum, but instead, we madee our own conservation law.
༼ʘ̚ل͜ʘ̚༽
ᕦ(ò_óˇ)ᕤ
Just like mathematics, creativity in physics helps a lot.
Coming up tomorrow: Chapter 2 of Plasma Physics!
(͡ ͡° ͜ つ ͡͡°) See you tomorrow, I've got HW to do! (☞ຈل͜ຈ)☞
