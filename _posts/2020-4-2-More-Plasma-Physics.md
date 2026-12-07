---
layout: post
title: "More Plasma, More Captain Phasma"
categories: PlasmaPhysics
comments: true
---
These are my notes for Chapter Two of *Introduction to Plasma Physics and Controlled Fusion* by Francis F. Chen. Its really a great book and its available online, so I would recommend that you check it out!

MLA Citation - Chen, Francis F. *Introduction to Plasma Physics and Controlled Fusion*. 3rd ed., Springer International Publishing Switzerland, 2016, *Springer Link*, [link.springer.com/content/pdf/10.1007%2F978-3-319-22309-4.pdf](https://link.springer.com/content/pdf/10.1007%2F978-3-319-22309-4.pdf.)

## 2.1 Introduction

A particular difficulty when working with plasma is the intermediate density.

What we mean by this is: consider a normal fluid.
Because its dense enough, the collision forces are much higher than the electromagnetic forces, so the electromagnetic forces can be safely neglected in analysis of the fluid.
Therefore, we can simply use fluid dynamics to describe the fluid, no what the fluid is made up of, charged or uncharged.

On the other hand, on the other extreme of low-density devices, consider an alternating-gradient synchotron.
Here, only the trajectories of a couple particles need to be calculated, meaning that we can use a more direct approach i.e. a Lagrangian approach (in the sense of Lagrange's view on continuum mechanics, *not* his formulation of classical mechanics).
Specifically, we can track each and every single particle with ease because there are only a few particles.

Now we consider how plasma behaves.
Due to its density being right in the middle of the objects discussed above, it is then intuitive that plasmas behave sometimes like fluids and sometimes like a collection of individual particles.

In order to best understand how plasmas behave, we first consider how a particle behaves in the prescence of electrical and magnetic fields i.e. we are going to start by studying single-particle motions.

## 2.2 $E = 0$

Consider a charged particle in a region with magnetic field $bold(B) = B bold(hat(z))$.
From definition of the cross product, all motion will happen in the $x y$ plane.
The equations of motion are therefore $dot(v)_x = frac(q B, m) v_y$ and $dot(v)_y = - frac(q B, m)$.
These are coupled differential equations, so we could use normal modes, but that takes lots of time, so instead we use a quick little trick ( ͡°( ͡° ͜ʖ( ͡° ͜ʖ ͡°)ʖ ͡°) ͡°): we take the time derivative of each equation.

That yields $dot.double(v)_x = frac(q B, m) dot(v)_y$.
But $dot(v)_y = - frac(q B, m) v_x$. Therefore,

$$
dot.double(v)_x = - (frac(q B, m))^2 v_x
$$

Similarly,

$$
dot.double(v)_x = - (frac(q B, m))^2 v_x
$$

In the phase space $\( v_x \, v_y \)$, this looks like an ellipse whose dimensions are dependent on initial conditions.
However, we do know that these equations descibe a simple harmonic oscillator.
This oscillator's frequency is known as the **cyclotron frequency**

$$
omega_c = frac(\| q \| B, m)
$$

We can see that the solution to these equations can be put in the form

$$
v_i = v_perp e^(i \( omega_c t + phi.alt_i \))
$$

Here:

- $v_perp$ is the velocity perpendicular to $bold(B)$
- $phi.alt_i$ is the phase

We can choose the phase so that

$$
v_x = dot(x) = v_perp e^(i omega_c t) arrow.r.double x - x_0 = - i v_perp / omega_c e^(i omega_c t)
$$

We can use the fact that $v_y = frac(m, q B) dot(v)_x$.
Therefore,

$$
v_y = frac(m, q B) dot(v)_x = plus.minus 1 / omega_c dot(v)_x = plus.minus i v_perp e^(i omega_c t)
$$

Integrating,

$$
y - y_0 = plus.minus v_perp / omega_c e^(i omega_c t)
$$

Taking the real part of each,

$$
x - x_0 = v_perp / omega_c sin omega_c t
$$

and

$$
y - y_0 = plus.minus v_perp / omega_c cos omega_c t
$$

We see that the motion of the particle is in a circle.
We call the radius of this circle the **Larmor radius**.

$$
r_L = v_perp / omega_c = frac(m v_perp, \| q \| B)
$$

We call the point $\( x_0 \, y_0 \)$ the **guiding center**.
This is the center of the orbit and is fixed, for now (¬‿¬).

### 2.2.2 Finite $E$

We now add in an electric field with $E_y = 0$, so $bold(E) = E_x bold(hat(x)) + E_z bold(hat(z))$.
We start with the $bold(hat(z))$-direction.
The equation of motion in this direction is

$$
frac(d v_z, d t) = frac(q E_z, m) arrow.r.double v_z = frac(q E_z, m) t + v_(0_z) arrow.r.double z - z_0 = frac(q E_z, 2 m) t^2 + v_(0_z) t
$$

This means that in the $bold(hat(z))$-direction, there is simply an acceleration along $bold(B)$.

#### Transverse Components

We now consider the transverse components: the $bold(hat(x))$- and $bold(hat(y))$-directions.

$$
dot(v)_x = q / m E_x + omega_c v_y
$$

$$
dot(v)_y = - omega_c v_x
$$

Differentiating, after assuming a constant $bold(E)$, we have, after a little manipulation and simplification,

$$
dot.double(v)_x = - omega_c^2 v_x
$$

$$
dot.double(v_y) = - omega_c^2 (E_x / B + v_y)
$$

We see that both the motion in both directions exhibits simple harmonic motion, so we can solve this to find

$$
v_x = v_perp e^(i omega_c t)
$$

$$
v_y = i v_perp e^(i omega_c t) - E_x / B
$$

We can define the guiding center drift to be $v_(g c) = E_x / B$, so we recover the Larmor motion we found before, albeit superimposed with a guiding center drift in the $- bold(hat(y))$-direction.

#### General Drift

We consider the general drift, for arbitrary $bold(E)$ and $bold(B)$.
We consider the homogenous part of the Lorentz force equation, so we can omit the $m bold(dot(v))$ term, because it simply is the Larmor rotation.

$$
bold(E) + bold(v) times bold(B) = 0 arrow.r.double bold(E) times bold(B) = bold(B) times (bold(v) times bold(B)) = bold(v) B^2 - bold(B) (bold(v) dot.op bold(B))
$$

Taking the transverse components, we can see that the electric field drift is

$$
bold(v)_E = frac(bold(E) times bold(B), B^2)
$$

The magnitude is

$$
v_E = E / B
$$

### 2.2.3 Gravitational Field

Sometimes, we need to consider non-electric forces when analyzing a particle.
We make the substitution $q bold(E) arrow.r bold(F)$, so the guiding center drift is then given by

$$
bold(v)_f = frac(bold(F) times bold(B), q B^2)
$$

If $bold(F)$ is the force of gravity, then

$$
bold(v)_g = frac(m bold(v) times bold(B), q B^2)
$$

There is a subtle difference here from the normal $bold(v)_E$, namely that the sign of the charge does indeed matter.
This means that ions and electrons will drift in opposite directions, giving a net current density in the plasma of

$$
bold(j) = n \( M + m \) frac(bold(g) times bold(B), B^2)
$$

## 2.3 Nonuniform $bold(B)$ Field

We now consider inhomogeneous fields for $bold(E)$ and $bold(B)$.

### 2.3.1 $nabla bold(B) perp bold(B)$: Grad-B Drift

Consider when the lines of force are straight, but their density increases in the $bold(hat(y))$-direction.

The gradient in $bold(B)$ causes the Larmor radius to vary, becoming larger at the bottom of the orbit than the top.
This should lead to a drift, with opposing directions for ions and electrons, perpendicular to both $bold(B)$ and $nabla bold(B)$.

We now consider the average motions in each direction.
Clearly, $chevron.l F_x chevron.r = 0$, because the particle spends equally as much time moving up and down.
From the work we've done above, we see that

$$
F_y = - q v_x B_z \( y \) approx - q v_perp B_0 cos \( omega_c t \) plus.minus q v_perp r_L cos^2 omega_c t frac(partial B, partial y)
$$

We have used a Taylor expansion of $B_z approx B_0 + y frac(partial B_z, partial y)$.
To be valid, this approximation requires $r \/ L lt.double 1$, where $L tilde.op frac(partial B_z, partial y)$.

We see that the first term averages to $0$ and the $cos^2$ averages to $1 / 2$, so

$$
chevron.l F_y chevron.r = plus.minus frac(q v_perp r_L, 2) frac(partial B, partial y)
$$

The guiding center's drift velocity is then

$$
bold(v)_(g c) = plus.minus frac(v_perp r_L, 2 B) frac(partial B, partial y) bold(hat(x))
$$

Since the choice of coordinates is arbitrary, we can generalize to find the grad-B drift.

$$
v_(nabla bold(B)) = plus.minus frac(v_perp r_L, 2) frac(bold(B) times nabla bold(B), B^2)
$$

Up to the $1 \/ 2$ factor, we could have derived this with dimensional analysis.
Note that this is in opposing directions for ions and electrons and causes a current transverse to $bold(B)$.

### 2.3.2 Curved B: Curvature Drift

Now we consider the case when the lines of force are curved with a constant radius of curvature $R_c$, with $B$ a constant.
Recall from electrodynamics that such a magnetic field doesn't obey Maxwell's equations, so in practice, we will always also have a grad-B drift superimposed to the curvature drift.

The average centrifugal force is

$$
bold(F)_(c f) = frac(m v_parallel^2 bold(R)_c, R_c)
$$

We have used $v_parallel^2$ to denote the average square of the velocity along $bold(B)$.

The curvature drift $bold(v)_R$ is then

$$
bold(v)_R = frac(m v_parallel^2, q B^2) frac(bold(R)_c times bold(B), R_c^2)
$$

#### Accompanying Grad-B drift

We must take into account the decrease of $B$ with raidus.
In a vacuum, we have $nabla times bold(B) = 0$, by Gauss's law of magnetism.
In cylindrical coordinates, $nabla times bold(B)$ has only a $bold(hat(z))$-component, since $bold(B)$ has only a $bold(hat(theta))$-component and $nabla B$ has only an $bold(hat(r))$-component.
We then have the differnential equation

$$
1 / r frac(partial, partial r) (r B_theta) = 0 arrow.r.double B_theta prop 1 / r
$$

Therefore,

$$
B prop 1 / R_c arrow.r.double frac(nabla B, B) = - bold(R)_c / R_c^2
$$

Evaluating the cross product to find the drift, we see that

$$
v_(nabla B) = frac(m v_perp^2, 2 q) frac(bold(R)_c times bold(B), R_c^2 B^2)
$$

Adding up the contributions from each drift,

$$
bold(v)_R + bold(v)_(nabla B) = frac(m bold(R)_c times bold(B), q R_c^2 B^2) (1 / 2 v_perp^2 + v_parallel^2)
$$

Because the drifts add, this means that its impossible to confine a plasma into a torus, as it will always drift out, no matter how the temperature and magnetic field vary.

Applying a Maxwellian distribution on $chevron.l v_parallel^2 chevron.r$ and $chevron.l 1 / 2 v_perp^2 chevron.r$, we see that each becomes $frac(K T, m)$, so

$$
chevron.l bold(v)_(R + nabla B) chevron.r = r_L / R_c v_(t h) bold(hat(y))
$$

### $nabla bold(B) parallel bold(B)$: Magnetic Mirrors

Now we consider a magnetic field which is pointed in the $z$-direction and whose magnitude varies in the $z$-direction.
Let the field be symmetric about the axis, so $B_theta = 0$ and $frac(partial, partial theta) = 0$.
Since the magnetic field lines converge and diverge, there is definitely a component in the radial direction: $B_r$.
We now show that this component generates a force that can trap a particle in a magnetic field.

From $nabla dot.op bold(B) = 0$, $1 / r frac(partial, partial r) (r B_r) + frac(partial B_z, partial z) = 0$.
Assuming that $frac(partial B_z, partial z)$ exists at $r = 0$ and $frac(partial^2 B_z, partial r thin partial z) approx 0$, we have

$$
r B_r = - integral_0^r r' frac(partial B_z, partial z) thin d r' approx 1 / 2 r^2 frac(partial B_z, partial z) #scale(x: 240%, y: 240%)[\|]_(r = 0) arrow.r.double B_r = - r / 2 frac(partial B_z, partial z) #scale(x: 240%, y: 240%)[\|]_(r = 0)
$$

Evaulating the Lorentz force and ignoring all inhomogenous terms, we see that the only force of interest is

$$
F_z = 1 / 2 q v_theta r frac(partial B_z, partial z)
$$

Taking the average over one complete gyration,

$$
chevron.l F_z chevron.r = - 1 / 2 frac(m v_perp^2, B) frac(partial B_z, partial z)
$$

We define the magnetic moment of a gyrating particle to be $mu equiv frac(m v_perp^2, 2 B)$, so

$$
chevron.l F_z chevron.r = - mu frac(partial B_z, partial z)
$$

We can generalize this to the general force on a diamagnetic particle, which we write as

$$
bold(F)_parallel = - mu nabla_parallel B
$$

Note that the magnetic moment is also $mu = I A$, for a current loop.

We now show that $mu$ remains invariant across changing $bold(B)$.
We first consider the component of the equation along $bold(B)$ and multiply both sides by $frac(d s, d t) = v_parallel$.

$$
m frac(d v_parallel, d t) = - mu frac(partial B, partial s) arrow.r.double m v_parallel frac(d v_parallel, d t) = frac(d, d t) (1 / 2 m v_parallel^2) = - mu frac(d B, d t)
$$

Energy must be conserved, so

$$
frac(d, d t) (1 / 2 m v_parallel^2 + 1 / 2 m v_perp^2) = frac(d, d t) (1 / 2 m v_parallel^2 + mu B) = 0
$$

With the condition we found above, we can substitute to find that $frac(d mu, d t) = 0$, as desired.

#### Magnetic Mirror

$mu$-invariance is the basis of one of the primary schemes of plasma confinement - the magnetic mirror.
As a particle moves from a weak $B$ to a strong $B$, $v_perp$ must increase in order to keep $mu$ a constant.
However, since energy must be conserved, $v_parallel$ must then decrease, as the magnetic force does no work.

This type of confinement isn't perfect, as a particle with $v_perp$ will have $mu = 0$ and will be free to escape.
We now further discuss the conditions required for a particle to escape.
A particle with $v_parallel = v_(parallel_0)$ and $v_perp = v_(perp_0)$ at the midplane between the two fields will have $v_perp = v'_perp$ and $v_parallel = 0$ at the turning point.
Let the two respective fields be $B_0$ and $B'$.
Using $mu$-invariance,

$$
v_(perp_0)^2 / B_0 = v_(perp_0) / B'
$$

Combining this with energy conservation, we see that

$$
B_0 / B' = v_(perp_0)^2 / v_0^2 equiv sin^2 theta
$$

Here, $theta$ is the pitch angle of the orbit in the weak-field region.
Particles with smaller $theta$ will mirror in regions of higher $B$.
However, if $theta$ is too small, then $B' > B_m$ and the particle doesn't mirror at all.

We see that the mirror ratio is

$$
sin^2 theta_m = B_0 / B_m equiv 1 / R_m
$$

This means that the non-mirror region is a cone, called a loss cone.
If a particle is in the loss cone, then it is not affected.

Note that the loss cone is independent of $q$ and $m$.
If no collisions occur, then both ions and electrons are sufficiently confined.
However, if they do occur, then particles can change their pitch angles and be scattered into the loss cone.
Electrons are usually lost more frequently because they are smaller and therefore have a higher collision frequency.

The magnetic mirror was first proposed by Enrico Fermi as a mechanism to accelerate cosmic rays.

## 2.4: Nonuniform $E$ Field

Now let the magnetic field be uniform and the electric field be nonuniform.
For simplicity, let $bold(E)$ point in the $bold(hat(x))$-direction and vary such that

$$
bold(E) = E_0 cos k x thin bold(hat(x))
$$

This means that the equations of motion are

$$
dot(v)_x = frac(q B, m) v_y + q / m E_x \( x \)
$$

$$
dot(v)_y = - frac(q B, m) v_x
$$

Putting the two equations together,

$$
dot.double(v)_x = - omega_c^2 v_x plus.minus frac(omega_c dot(E)_x, B)
$$

$$
dot.double(v)_y = - omega_c^2 v_y - frac(omega_c^2 E, B)
$$

If the electric field is weak, then we can treat the orbit as undisturbed and try to "extrapolate" from there (you'll see how later).
We know that $x equiv x_0 + r_L sin omega t$, so we can substitute this into the equation of motion above.
Moreover, since we need to find a speed $v_E$, we take the average motion, so all terms involving a sine or cosine are gone.
Therefore, $chevron.l v_x chevron.r = 0$.
Taking the Larmor radius as small, or $k r_L lt.double 1$, we can Taylor approximate (specifically, a Maclaurin series) around 0 to find that

$$
chevron.l v_y chevron.r = - E_0 / B cos k x_0 (1 - 1 / 4 k^2 r_L^2)
$$

The usual $bold(E) times bold(B)$ drift adds, and using linearity, we can say

$$
bold(v)_E = frac(bold(E) times bold(B), B^2) (1 - 1 / 4 k^2 r_L^2)
$$

Moreover, we can further correct this drift velocity by accounting for the (multi-dimensional) second derivative.
We do this by substituting $i k$ with $nabla$.
Therefore,

$$
bold(v)_E = (1 + 1 / 4 r_L^2 nabla^2) frac(bold(E) times bold(B), B^2)
$$

This is called the finite-Larmor-radius effect.

Since $r_L$ is much larger for electrons that for protons, the drift velocity is now dependent on species.
If a density clump occcurs within a plasma, the electric field can cause the different species to separate, resulting in the production of more electric fields.
If there is a feedback mechanism capable to self-enhancing itself through this effect, the plasma is not stable.
This instability is called a drift instability, which will be discussed later.
The grad-B drift is therefore a finite-Larmor-radius effect and also causes charges to separate.

However, the grad-B drift is proportional to $k r_L$, whereas this drift is proportional to $k^2 r_L^2$.
This means that this effect is only important at relatively large $k$.
For this reason, drift instabilities belong to another class of instabilites called microinstabilites.

## 2.5: Time-Varying $E$ Field

Let $bold(E)$ point parallel to the x-axis.
We first consider the case when it varies sinusoidally in time.

$$
E \( t \) = E_0 e^(i omega t)
$$

Since $dot(E) = i omega E$, we write the equation of motion as

$$
dot.double(v)_x = - omega_c^2 (v_x minus.plus i frac(omega tilde(E), omega_c B))
$$

Let $tilde(v)_P equiv plus.minus i frac(omega tilde(E)_x, omega_c B)$ and $tilde(v)_E = tilde(E)_x / B$.
Therefore,

$$
dot.double(v)_x = - omega_c^2 (v_x - tilde(v)_p)
$$

$$
dot.double(v)_y = - omega_c^2 (v_y - tilde(v)_E)
$$

We can easily solve this to find that

$$
v_x = v_perp e^(i omega_c t) + tilde(v)_p
$$

$$
v_y = plus.minus i v_perp e^(i omega_c t) + tilde(v)_E
$$

We also see that the equations of motion aren't satisfied unless $omega^2 lt.double omega_c^2$.
Making the approximation that $bold(E)$ varies slowly, this condition holds, so this is the solution.

### Polarization Effects

We know that the guiding center motion due to a time-varying electric field.
Generalizing to arbitrary electric fields, we see that there is a new drift along the direction of $bold(E)$, called the polarization drift.
We find it by replacing $i omega$ with $frac(partial, partial t)$, so we can generalize the equation into

$$
bold(v)_p = plus.minus frac(1, omega_c B) frac(d bold(E), d t)
$$

Since this is in opposing directions depending on the species of the particle, this particular drift also has an associated polarization.
