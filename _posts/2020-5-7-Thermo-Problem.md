---
layout: post
title: "Using the Equipartition Theorem on Photons"
categories: misc
comments: true
---

I've realized that there are very few topics of physics covered on this site, so this post is meant to fix it a little bit.
Let's do a thermodynamics problem today then.
So let's start with some discussion of the equiparition theorem: what exactly is it and why should you really care?
After all, equipartition is a pretty big word and you would have probably tuned out by now if a professor was lecturing about this.
This is important some problems, like the one we will solve today!
Let's get started, shall we?

## Problem

The energy of a photon is $E = p c$.
Treating the photon as a classical object, compute the average energy of a photon at temperature $T$.
In addition, find the adiabatic index $gamma$ for a 3D photon gas.

## Solution

We start by using the title of this post to help us out a lot.
Using the Pythagorean theorem because we need to work in 3 dimensions,

$$
E = c sqrt(p_x^2 + p_y^2 + p_z^2)
$$

Next, using the equipartition theorem, we can find the following expressions.

$$
k_B T = ⟨p_x frac(partial E, partial x)⟩ = c ⟨p_x^2 / sqrt(p_x^2 + p_y^2 + p_z^2)⟩
$$

$$
k_B T = ⟨p_y frac(partial E, partial x)⟩ = c ⟨p_y^2 / sqrt(p_x^2 + p_y^2 + p_z^2)⟩
$$

$$
k_B T = ⟨p_z frac(partial E, partial x)⟩ = c ⟨p_z^2 / sqrt(p_x^2 + p_y^2 + p_z^2)⟩
$$

Using linearity after adding all three equations up, we have

$$
3 k_B T = c ⟨frac(p_x^2 + p_y^2 + p_z^2, sqrt(p_x^2 + p_y^2 + p_z^2))⟩ = c ⟨sqrt(p_x^2 + p_y^2 + p_z^2)⟩
$$

This is a big yayyyyy because we recognize the expression on the far right: the energy of a photon.
Therefore,

<div class="boxed-equation">

$$
⟨E⟩ = 3 k_B T
$$

</div>

Finally, we can use this to finish off the problem.
Recall from statistical mechanics that the volumetric heat coefficient is

$$
C_V = frac(partial chevron.l E chevron.r, partial T) #scale(x: 240%, y: 240%)[\|]_V = 3 k_B
$$

We can also use the fact that $C_P = C_V + k_B$ to find that

$$
C_P = 4 k_B
$$

Finally, since $gamma = C_P / C_V$, so finally

<div class="boxed-equation">

$$
gamma = 4 / 3
$$

</div>
