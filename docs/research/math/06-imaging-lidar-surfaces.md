# Mathematical reference 6: photogrammetry, lidar, surfaces

## Coverage

Every entry has the same nine parts: purpose; inputs and outputs; symbols; formulas; constants; accuracy and limits; numerical care; example; sources.

| Entry | Title | State | Worked examples | Of these published |
|---|---|---|---|---|
| A.1 | Frames and elementary rotations | done | 1 | 1 |
| A.2 | Omega, phi, kappa: matrix, angles, derivatives | done | 1 | – |
| A.3 | Quaternion, axis and angle | done | 1 | – |
| A.4 | Roll, pitch, yaw to omega, phi, kappa | done | 1 | – |
| A.5 | Conventions of Pix4D, Metashape, OpenCV | done; Metashape's angles only from a community manual | 1 | – |
| A.6 | Collinearity equations, partials, inverse | done | 1 | – |
| A.7 | Interior orientation: pixels, principal point | done | 1 | – |
| A.8 | Brown-Conrady distortion | done; Brown's papers not readable | 1 | – |
| A.9 | Fisheye models | done | 1 | – |
| A.10 | Rolling shutter, in outline | done | 1 | – |
| A.11 | Ground sample distance, scale, overlap, flight plan | done | 2 | 1 |
| A.12 | Predicted accuracy of a flight | done | 1 | – |
| A.13 | Relief displacement | done | 2 | 1 |

Groups B to F: not written yet.

## 0. How to read this document

Examples are marked:

- **published**: input and result are copied from the cited source. "Recomputed" means that the formulas as written here were also run on the input and gave the printed digits.
- **derived**: computed for this document from the formulas as written, in double precision with a throw-away script. Not yet checked independently.

A line **Second route** says how a derived number was computed again by other formulas. The same author made both routes, so it finds slips, not wrong ideas.

### 0.1 Notation

| Symbol | Meaning | Unit |
|---|---|---|
| $\mathbf X=(X,Y,Z)$ | object point in a **Cartesian, right-handed** object frame $E$: X east, Y north, Z up (local tangent frame, or grid with the cautions of A.1) | m |
| $\mathbf X_0=(X_0,Y_0,Z_0)$ | projection centre of an image, in $E$ | m |
| camera frame $c$ | $x$ to the right in the image, $y$ up in the image, $z$ **back** (away from the scene) | |
| $R$ | rotation **camera to object**: $\mathbf X-\mathbf X_0=R\,\mathbf u$. Columns of $R$ are the camera axes in $E$ | – |
| $M=R^T$ | rotation object to camera, the matrix $M$ of US textbooks | – |
| $\mathbf u=(u_1,u_2,u_3)$ | object point in the camera frame, $\mathbf u=R^T(\mathbf X-\mathbf X_0)$; $u_3<0$ in front of the camera | m |
| $\omega,\varphi,\kappa$ | rotation angles of $R$ (A.2) | rad |
| $\psi,\vartheta,\phi_r$ | yaw (heading), pitch, roll (A.4) | rad |
| $c$ | principal distance (calibrated focal length), positive | mm, m or pixels |
| $x_p,y_p$ | principal point in the image frame of A.7 | as $c$ |
| $x,y$ | image coordinates, right and up, free of distortion | as $c$ |
| $a,b$ | normalised image coordinates in the OpenCV sense, $a$ right, $b$ **down** (A.5) | – |
| $r$ | radial distance; $r^2=a^2+b^2$ or $x^2+y^2$ as the entry says | |
| $H$ | flying height above the ground point or mean terrain, $Z_0-Z$ | m |
| $B$ | base, distance between two projection centres | m |
| $G$ | ground sample distance (GSD) | m per pixel |
| $p$ | pixel pitch on the sensor | m |
| $[\mathbf a]_\times$ | matrix with $[\mathbf a]_\times\mathbf b=\mathbf a\times\mathbf b$ | |
| $\operatorname{atan2}(y,x)$ | arctangent with quadrant, **sine-like part first** | rad |
| $\rho''$ | $648000/\pi=206264.806247096$ | arc seconds per rad |

$$[\mathbf a]_\times=\begin{bmatrix}0&-a_3&a_2\\a_3&0&-a_1\\-a_2&a_1&0\end{bmatrix}$$

Adjustment symbols ($A$, $P$, $N$, $v=\hat\ell-\ell$, $l=\ell-f(x^0)$, $\sigma_0$) are those of `03-adjustment.md` 0.1. Datums, projections and convergence $\gamma$ are in `01-geodesy.md`.
In this document $\varphi$ is the photogrammetric angle; latitude does not occur except where it is named.

### 0.2 Sources and their terms

All were read on **2026-12-24**. Entries cite the short name.

| Key | Source | Terms |
|---|---|---|
| [PXR] | Pix4D, *Yaw, Pitch, Roll and Omega, Phi, Kappa angles and conversion*, January 2021. [PDF](https://data.pix4d.com/misc/KB/documents/Pix4D_Yaw_Pitch_Roll_Omega_to_Phi_Kappa_angles_and_conversion.pdf) | free to read, copyright kept |
| [PXI] | Pix4D, *How are the Internal and External Camera Parameters defined?*, equations 1–12 (images on the page), copyright line 2026. [Page](https://support.pix4d.com/hc/en-us/articles/202559089) | free to read, copyright kept |
| [OPF] | *Open Photogrammetry Format specification* 1.0.5, February 2024. [Calibrated cameras](https://pix4d.github.io/opf-spec/specification/calibrated_cameras.html), [input cameras](https://pix4d.github.io/opf-spec/specification/input_cameras.html) | public specification |
| [BH] | M. Bäumker, F.J. Heimes, *New calibration and computing method for direct georeferencing of image and scanner data using the position and angular data of an hybrid inertial navigation system*, OEEPE workshop, 2002. [Copy at Pix4D](https://data.pix4d.com/misc/KB/documents/New+Calibration+and+Computing+Method+for+Direct+Georeferencing+of+Image+and+Scanner+Data+Using.pdf) | free to read, copyright kept |
| [MS] | Agisoft, *Metashape User Manual, Standard Edition, Version 2.2*, Appendix D, pp. 115–116. [PDF](https://www.agisoft.com/pdf/metashape_2_2_en.pdf) | free to read, copyright kept |
| [MSX] | *Metashape Expert Manual*, community project. Pages on [angles](https://photogrammetrycommunity.github.io/metashape-expert-manual/topics/scripting/ypr-rotation-conventions/) and [distortion](https://photogrammetrycommunity.github.io/metashape-expert-manual/workflow/camera-calibration/distortion-model-opencv-colmap/), both marked "unverified" by their authors | secondary witness only |
| [CV] | OpenCV 4.x documentation of module calib3d, read in its [source text](https://raw.githubusercontent.com/opencv/opencv/4.x/modules/calib3d/include/opencv2/calib3d.hpp) | Apache 2.0 |
| [ASP] | NASA Ames Stereo Pipeline documentation, chapter *Frame camera models*. [Page](https://stereopipeline.readthedocs.io/en/latest/pinholemodels.html) | open documentation of an Apache 2.0 program |
| [ROT] | J. Bethel, *Rotation matrices*, CE 503 slides, Purdue University, Fall 2005. [PDF](https://engineering.purdue.edu/~bethel/rot3.pdf) | free to read, no licence stated |
| [ESR] | Esri, *Orientation data coordinate system conventions*, ArcGIS Reality Studio 2025.2. [Page](https://doc.esri.com/en/arcgis-reality-studio/2025.2/help/coordinate-system-conventions.html) | free to read, copyright kept |
| [VAU] | J. Vautherin and others, *Photogrammetric accuracy and modeling of consumer cameras*, FIG Working Week 2017. [PDF](https://fig.net/resources/proceedings/fig_proceedings/fig2017/papers/ts02c/TS02C_vautherin_rutishauser_et_al_8517.pdf) | free to read, copyright kept |
| [PSU] | Q. Abdullah, GEOG 892, Penn State, pages [Geometry of Vertical Image](https://courses.ems.psu.edu/geog892/node/657) and [Designing a Flight Route](https://courses.ems.psu.edu/geog892/node/658) | figures marked CC BY-NC-SA 4.0 |
| [SOT] | University of Southampton, *Measuring Height*. [Page](https://generic.wordpress.soton.ac.uk/tda/?p=548) | free to read, no licence stated |

"Derivation" as a source means: the formula follows from the cited ones in a few lines, was derived for this document, and is checked by its second route. No published page is claimed for it.

---

# A. The camera

## A.1 Frames and elementary rotations

**Purpose.** One frame and one direction of rotation for everything that follows. Most errors in exchanging camera data are errors in this entry.

**Inputs and outputs.** Angle $\alpha$ (rad, positive anticlockwise when one looks against the axis, that is, from its tip towards the origin). Out: $3\times3$ matrix.

**Symbols.** 0.1.

**Formulas.** Matrices that **turn a vector** (equal to: take coordinates in the turned frame to the fixed frame):
$$R_x(\alpha)=\begin{bmatrix}1&0&0\\0&\cos\alpha&-\sin\alpha\\0&\sin\alpha&\cos\alpha\end{bmatrix},\
R_y(\alpha)=\begin{bmatrix}\cos\alpha&0&\sin\alpha\\0&1&0\\-\sin\alpha&0&\cos\alpha\end{bmatrix},\
R_z(\alpha)=\begin{bmatrix}\cos\alpha&-\sin\alpha&0\\\sin\alpha&\cos\alpha&0\\0&0&1\end{bmatrix}$$
$$R_i(\alpha)^{-1}=R_i(\alpha)^T=R_i(-\alpha),\qquad \frac{dR_x}{d\alpha}=[\mathbf e_x]_\times R_x=R_x[\mathbf e_x]_\times\ \text{(same for }y,z)$$
For any rotation $Q$: $Q[\mathbf a]_\times Q^T=[Q\mathbf a]_\times$.

Many texts, `05-gnss.md` and [ROT] use the transposed matrices $\mathbf R_i(\alpha)=R_i(\alpha)^T$, which turn the **frame**. A product $R_x(\omega)R_y(\varphi)R_z(\kappa)$ here is the transpose of their $\mathbf R_z(\kappa)\mathbf R_y(\varphi)\mathbf R_x(\omega)$.

The object frame must be Cartesian. Working directly in a map projection adds: Earth curvature ($s^2/2R$ in height: 7.8 cm at 1 km), a scale that differs in plan and height, and convergence. Do the adjustment in a local tangent frame (`01-geodesy.md` A.6) and convert the results.

**Constants.** None.

**Accuracy and limits.** Exact.

**Numerical care.** After many products restore orthogonality: $R\leftarrow UV^T$ from the singular value decomposition $R=USV^T$. Test $\det R=+1$: a value of $-1$ means a left-handed frame got in (NEU, or image $y$ up mixed with $z$ forward).

**Example (published, recomputed) [ROT], example 3.** $M=\mathbf R_x(25°)\mathbf R_z(-60°)$ in the frame-turning form:
$$M=\begin{bmatrix}0.5000&-0.8660&0\\0.7849&0.4532&0.4226\\-0.3660&-0.2113&0.9063\end{bmatrix}$$
Row 2 by hand: $\cos25°\sin60°=0.90631\cdot0.86603=0.7849$; $\cos25°\cos60°=0.4532$; $\sin25°=0.4226$.

**Sources.** [PXR] equations 1 and 4; [BH] section 2; [ROT].

## A.2 Omega, phi, kappa: matrix, angles, derivatives

**Purpose.** The usual three numbers for the attitude of an aerial photograph.

**Inputs and outputs.** $\omega,\kappa\in(-\pi,\pi]$, $\varphi\in[-\pi/2,\pi/2]$ to $R$ (camera to object), and back. All zero: camera looks straight down, top of the image north.

**Symbols.** 0.1.

**Formulas.** Order $\omega$, then $\varphi$ about the turned axis, then $\kappa$ about the twice turned axis:
$$R=R_x(\omega)R_y(\varphi)R_z(\kappa)=\begin{bmatrix}c_\varphi c_\kappa&-c_\varphi s_\kappa&s_\varphi\\c_\omega s_\kappa+s_\omega s_\varphi c_\kappa&c_\omega c_\kappa-s_\omega s_\varphi s_\kappa&-s_\omega c_\varphi\\s_\omega s_\kappa-c_\omega s_\varphi c_\kappa&s_\omega c_\kappa+c_\omega s_\varphi s_\kappa&c_\omega c_\varphi\end{bmatrix}$$
Back:
$$\omega=\operatorname{atan2}(-R_{23},R_{33}),\quad\varphi=\operatorname{atan2}\Big(R_{13},\sqrt{R_{23}^2+R_{33}^2}\Big),\quad\kappa=\operatorname{atan2}(-R_{12},R_{11})$$
The other order in use, phi-omega-kappa: $R=R_y(\varphi')R_x(\omega')R_z(\kappa')$ with
$$\varphi'=\operatorname{atan2}(R_{13},R_{33}),\quad\omega'=\operatorname{atan2}\Big(-R_{23},\sqrt{R_{21}^2+R_{22}^2}\Big),\quad\kappa'=\operatorname{atan2}(R_{21},R_{22})$$
Convert between orders only through $R$. Derivatives, exact:
$$\frac{\partial R}{\partial\omega}=[\mathbf e_x]_\times R,\qquad\frac{\partial R}{\partial\varphi}=[(0,\cos\omega,\sin\omega)]_\times R,\qquad\frac{\partial R}{\partial\kappa}=R\,[\mathbf e_z]_\times$$

Where sources differ:

| Source | Matrix | Relation |
|---|---|---|
| [PXR], [PXI], [OPF], [ESR] (0) | camera to object $R_x(\omega)R_y(\varphi)R_z(\kappa)$ | as here |
| [ESR] (1) | camera to object $R_y(\varphi)R_x(\omega)R_z(\kappa)$ | second order above |
| US textbooks, [ROT] | $M$ object to camera, $M=R^T$, $\varphi=\sin^{-1}M_{31}$ | same angles, matrix transposed |
| [BH] program PATB | prints the matrix above as "object to image" | [PXR] footnote 1 states that this is the inverse; the direction here is the right one, because with it the third column is the camera axis in the object frame |
| [BH] program BLUH | order $\varphi,\omega,\kappa$ with axes x along the strip | see [BH] |

**Constants.** None.

**Accuracy and limits.** At $\varphi=\pm90°$ only $\omega+\kappa$ (for $+90°$) or $\kappa-\omega$ (for $-90°$) is defined. Horizontal views near east and west, façade and oblique images come close to it: use A.3 inside the adjustment and give angles only in reports.

**Numerical care.** Do not use $\sin^{-1}$ near $\pm90°$: half the digits are lost. If $\sqrt{R_{23}^2+R_{33}^2}<10^{-9}$ set $\omega=0$, $\kappa=\operatorname{atan2}(R_{21},R_{22})$ (from $\varphi=\pm90°$, $\omega=0$).

**Example (derived).** $\omega=2°$, $\varphi=-3°$, $\kappa=40°$:
$$R=\begin{bmatrix}0.764994606&-0.641906692&-0.052335956\\0.640996862&0.766751840&-0.034851668\\0.062500210&-0.006885846&0.998021197\end{bmatrix}$$
In the other order the same $R$ is $\varphi'=-3.001825289°$, $\omega'=1.997257958°$, $\kappa'=39.895285670°$. Taking one triple for the other here turns the image by 0.105° and moves its corners by about 9 pixels in 5000.
**Second route.** Both triples put back into their products give the same matrix to $10^{-16}$; the three derivatives agree with central differences (step $10^{-6}$) to $10^{-10}$.

**Sources.** [PXR] equations 4 and 10; [PXI] equation 1; [BH] section 3 and table 1; [ESR]; derivatives: derivation.

## A.3 Quaternion, axis and angle

**Purpose.** Attitude without a singular place; small corrections in an adjustment.

**Inputs and outputs.** Unit quaternion $q=(q_0,q_1,q_2,q_3)$, scalar first; or rotation vector $\boldsymbol\theta=\theta\,\mathbf n$ (rad), $|\mathbf n|=1$, $0\le\theta\le\pi$; to $R$ and back.

**Symbols.** $\mathbf q_v=(q_1,q_2,q_3)$; $\boldsymbol\delta$ small rotation (rad) in the camera frame.

**Formulas.** $q_0=\cos\frac\theta2$, $\mathbf q_v=\mathbf n\sin\frac\theta2$;
$$R(q)=\begin{bmatrix}q_0^2+q_1^2-q_2^2-q_3^2&2(q_1q_2-q_0q_3)&2(q_1q_3+q_0q_2)\\2(q_1q_2+q_0q_3)&q_0^2-q_1^2+q_2^2-q_3^2&2(q_2q_3-q_0q_1)\\2(q_1q_3-q_0q_2)&2(q_2q_3+q_0q_1)&q_0^2-q_1^2-q_2^2+q_3^2\end{bmatrix}$$
Rodrigues: $R(\boldsymbol\theta)=I+\dfrac{\sin\theta}{\theta}[\boldsymbol\theta]_\times+\dfrac{1-\cos\theta}{\theta^2}[\boldsymbol\theta]_\times^2$.

Matrix to quaternion. Compute the four numbers
$$4q_0^2=1+R_{11}+R_{22}+R_{33},\ 4q_1^2=1+R_{11}-R_{22}-R_{33},\ 4q_2^2=1-R_{11}+R_{22}-R_{33},\ 4q_3^2=1-R_{11}-R_{22}+R_{33}$$
take the **largest** and its positive root, and the other three from
$$4q_0q_1=R_{32}-R_{23},\ 4q_0q_2=R_{13}-R_{31},\ 4q_0q_3=R_{21}-R_{12},\ 4q_1q_2=R_{12}+R_{21},\ 4q_1q_3=R_{13}+R_{31},\ 4q_2q_3=R_{23}+R_{32}$$
Quaternion to axis and angle: $\theta=2\operatorname{atan2}(|\mathbf q_v|,q_0)$, $\mathbf n=\mathbf q_v/|\mathbf q_v|$ (first change the sign of $q$ if $q_0<0$).
Product, $R(q\circ s)=R(q)R(s)$: $q\circ s=(q_0s_0-\mathbf q_v\!\cdot\!\mathbf s_v,\ q_0\mathbf s_v+s_0\mathbf q_v+\mathbf q_v\times\mathbf s_v)$. Inverse $(q_0,-\mathbf q_v)$.

Update in an adjustment: unknowns $\boldsymbol\delta$ (three, start 0 in each iteration), $R\leftarrow R\,R(\boldsymbol\delta)$, or $q\leftarrow q\circ(1,\boldsymbol\delta/2)$ normalised. To first order $R(\boldsymbol\delta)=I+[\boldsymbol\delta]_\times$. From the angles: $\boldsymbol\delta=R^T\mathbf e_x\,d\omega+R^T(0,\cos\omega,\sin\omega)^T\,d\varphi+\mathbf e_z\,d\kappa$, which also carries the covariance of $(\omega,\varphi,\kappa)$ over.

**Constants.** None.

**Accuracy and limits.** Exact, no singular attitude. $q$ and $-q$ are the same rotation. Programs differ in the place of the scalar (first or last) and in the direction (camera to object, or the inverse): test with one known image.

**Numerical care.** For $\theta<10^{-4}$ use $\sin\theta/\theta\approx1-\theta^2/6$ and $(1-\cos\theta)/\theta^2\approx\frac12-\theta^2/24$. Never take $\theta$ from $\cos^{-1}((\operatorname{tr}R-1)/2)$ for small angles.

**Example (derived).** $R$ of A.2: $q=(0.939383793,\ 0.007442598,\ -0.030561568,\ 0.341421569)$; $\theta=40.103342647°$; $\mathbf n=(0.021706924,\ -0.089135226,\ 0.995782969)$; $\boldsymbol\theta=(0.015193444,\ -0.062388897,\ 0.696983721)$ rad.
**Second route.** $R(q)$ and Rodrigues' formula with $\boldsymbol\theta$ both return $R$ to $10^{-16}$.

**Sources.** [ROT] (axis and quaternion forms, transposed there); quaternion of a camera to object rotation in the form of `03-adjustment.md` I.10; largest-element rule and update: derivation.

## A.4 Roll, pitch, yaw to omega, phi, kappa

**Purpose.** Turns the attitude of an inertial unit or a drone gimbal into the attitude of the image.

**Inputs and outputs.** Yaw $\psi$ (from **true north**, clockwise, 0 to $2\pi$), pitch $\vartheta$ (nose up positive), roll $\phi_r$ (right wing down positive); camera mounting $C_c^b$; position. Out: $R$, then angles by A.2.

**Symbols.** Body frame $b$: x forward, y right, z down. Navigation frame $n$: north, east, down at the camera. $C_b^n$ takes body to navigation coordinates. $\gamma$ convergence, `01-geodesy.md`.

**Formulas.**
$$C_b^n=R_z(\psi)R_y(\vartheta)R_x(\phi_r),\qquad T=\begin{bmatrix}0&1&0\\1&0&0\\0&0&-1\end{bmatrix}\ (n\text{ to east, north, up; }T=T^T=T^{-1})$$
$$R=C_n^E\,C_b^n\,C_c^b$$
$C_n^E$ goes from the navigation frame at the camera to ECEF and from there to the object frame. With $S(\cdot)$ the $3\times3$ matrix "ECEF to east, north, up" of `01-geodesy.md` A.6 at the camera ($S_i$) and at the origin of the object frame ($S_0$):
$$C_n^E=S_0\,S_i^T\,T$$
Near the origin $S_0S_i^T\approx I$. The error of leaving it out is about $\Delta\lambda\sin(\text{lat})$ in yaw and $d/R$ in tilt: at $d=1$ km, 0.009° (32″) in tilt.

Usual mounting, camera looking down with the top of the image forward: $C_c^b=T$. Then, with $C_n^E=T$, exactly
$$R=T\,C_b^n\,T=R_z(-\psi)\,R_x(\vartheta)\,R_y(\phi_r)$$
Object frame along **grid** north: $R_{\text{grid}}=R_z(\gamma)R$, that is, $\psi_{\text{grid}}=\psi-\gamma$ ($\gamma$ positive when grid north lies east of true north).
Back: $C_b^n=T R\,T$, then $\psi=\operatorname{atan2}(C_{21},C_{11})$, $\vartheta=\operatorname{atan2}(-C_{31},\sqrt{C_{32}^2+C_{33}^2})$, $\phi_r=\operatorname{atan2}(C_{32},C_{33})$.
Boresight: when the camera is turned by small known angles against the body, $C_c^b=T\,R(\boldsymbol\beta)$, $\boldsymbol\beta$ in the camera frame. Lever arm: $\mathbf X_0=\mathbf X_{\text{ref}}+C_n^EC_b^n\,\mathbf a^b$, $\mathbf a^b$ from the reference point of the navigation solution to the projection centre, body frame.

**Constants.** None.

**Accuracy and limits.** Exact rotations. Which "yaw" a device gives (true, magnetic or grid north; aircraft or gimbal) is a question for its manual; the maker of [PXR] warns that definitions differ between makers. A gimbal angle for nadir may be written $-90°$: then the zero attitude looks at the horizon and $C_c^b$ is another matrix: camera x (right) $=\mathbf e_y^b$, camera y (up) $=-\mathbf e_z^b$, camera z (back) $=-\mathbf e_x^b$; these are its columns.

**Numerical care.** Gimbal lock at $\vartheta=\pm90°$: work with the matrices, not with angles.

**Example (derived).** $\psi=60°$, $\vartheta=5°$, $\phi_r=-2°$, usual mounting, $C_n^E=T$:
$$R=\begin{bmatrix}0.497061231&0.862729916&-0.092882856\\-0.867018690&0.498097349&-0.013327474\\0.034766694&0.087155743&0.995587843\end{bmatrix}$$
$\omega=0.766946302°$, $\varphi=-5.329477544°$, $\kappa=-60.051634969°$. With $\gamma=+1.2°$: $\omega=0.878700200°$, $\varphi=-5.312244328°$, $\kappa=-58.846565882°$. All three angles change, not only $\kappa$.
**Second route.** $R_z(-60°)R_x(5°)R_y(-2°)$ gives the same matrix to $10^{-16}$. Plain check: $\psi=90°$, no tilt gives $\kappa=-90°$: top of the image to the east, as [PXR]'s maker states for this case.

**Sources.** [PXR] equations 1–11; [BH] sections 2 and 4; [OPF] (same product for yaw, pitch, roll); short form with $R_z(-\psi)$: derivation.

## A.5 Conventions of Pix4D, Metashape, OpenCV

**Purpose.** Reads and writes camera files of the common programs without a mirrored or turned image.

**Inputs and outputs.** Pose and interior orientation in one convention to another.

**Symbols.** $F=\operatorname{diag}(1,-1,-1)$. Computer vision frame $v$: x right, y **down**, z **forward**.

**Formulas.** $\mathbf u_v=F\,\mathbf u$. World to camera in OpenCV: $\mathbf u_v=R_{cv}\mathbf X+\mathbf t$:
$$R_{cv}=F R^T,\quad\mathbf t=-R_{cv}\mathbf X_0;\qquad R=R_{cv}^TF,\quad\mathbf X_0=-R_{cv}^T\mathbf t$$
Normalised coordinates: $a=u_{v1}/u_{v3}=-u_1/u_3$, $b=u_{v2}/u_{v3}=u_2/u_3$.

| | Pix4D [PXI], [OPF] | Metashape [MS] | OpenCV [CV] |
|---|---|---|---|
| Camera axes | right, up, back | right, down, forward | right, down, forward |
| Rotation stored | camera to world, $\omega,\varphi,\kappa$ | camera to chunk, $4\times4$ matrix; the angles offered in several systems | world to camera, rotation vector and $\mathbf t$ |
| Pixel origin | [PXI]: lower left corner of the image; [OPF]: top left corner of the top left pixel | corner of the image, centre of the first pixel at (0.5, 0.5) | centre of the first pixel at (0, 0) |
| Principal point | absolute $(c_x,c_y)$ | **offset** from the image centre $(w/2,h/2)$ | absolute $(c_x,c_y)$ |
| Focal length | one, pixels | one, pixels, with $B_1,B_2$ | two, pixels |
| Radial terms | 3 | 4 | 3, or 6 as a rational function |
| Tangential terms | $T_1,T_2$ | $P_1,P_2$ in the opposite order of OpenCV | $p_1,p_2$ |

Distortion coefficients, all in the direction ideal to distorted, dimensionless (formulas in A.8). With OpenCV as the hub:

| To OpenCV | from Metashape | from Pix4D |
|---|---|---|
| $k_1,k_2,k_3$ | $K_1,K_2,K_3$ ($K_4$ has no counterpart in the 3-term form) | $R_1,R_2,R_3$ |
| $p_1$ | $P_2$ | $T_1$ |
| $p_2$ | $P_1$ | $-T_2$ |
| $f_x,\ f_y$ | $f+B_1,\ f$ ($B_2$ must be 0) | $f,\ f$ |
| $c_x,\ c_y$ | $\frac w2+c_x-\frac12,\ \frac h2+c_y-\frac12$ | from [OPF]: $c_x-\frac12,\ c_y-\frac12$ |

The sign of $T_2$ follows from the printed formulas: Pix4D's $x_h=X'/Z'$ is $-a$ and $y_h=Y'/Z'$ is $b$; put this into its equation 6 and compare with A.8. It is a derivation from the documentation and has not been tried on a real project.
Metashape's reference angles, by the community manual: $R=R_z(-\psi)R_x(\vartheta)R_y(\phi_r)$, zero attitude looking down; this is the formula of A.4. Its scripting function `ypr2mat` is said to use the opposite sign of pitch.

**Constants.** Half a pixel, $\frac12$.

**Accuracy and limits.** The half pixel shifts a ground point by half a GSD if it is wrong in one place and is absorbed by the principal point if it is wrong in the calibration as a whole. Coefficients can be carried over only between models of the **same direction** and the same normalisation. Otherwise fit new ones (A.8). Undistorted images avoid the question.

**Numerical care.** After reading, project one tie point with its known image position. An error of more than a pixel is a wrong convention, not noise.

**Example (derived).** Metashape: $w=8192$, $h=5460$, $f=8000$, offsets $(12.5,-8.25)$, $K=(-0.12,\,0.045,\,-0.008)$, $P_1=-0.0004$, $P_2=0.0006$. OpenCV: $c_x=4108.0$, $c_y=2721.25$, $k=(-0.12,0.045,-0.008)$, $p_1=0.0006$, $p_2=-0.0004$. For $a=0.45$, $b=-0.30$: distorted $(0.435406423,-0.290173449)$ (A.8). Metashape pixel $(7591.751387,\,400.362409)$, OpenCV pixel $(7591.251387,\,399.862409)$: the same place, half a pixel apart in name.
**Second route.** $4096+12.5+8000\cdot0.435406423=7591.751$; $4108+8000\cdot0.435406423=7591.251$.

**Sources.** [PXI], [OPF], [MS], [CV]; order of $P_1,P_2$ and the half pixel also in [MSX]. Pose relation: derivation.

## A.6 Collinearity equations, partials, inverse

**Purpose.** The observation equation of photogrammetry: object point, projection centre and image point lie on one line.

**Inputs and outputs.** $\mathbf X,\mathbf X_0$ (m), $R$, $c,x_p,y_p$ (m on the sensor, or pixels) to $x,y$; and back to the ground for a given height.

**Symbols.** 0.1. $\mathbf D=\mathbf X-\mathbf X_0$.

**Formulas.** $\mathbf u=R^T\mathbf D$,
$$x=x_p-c\,\frac{u_1}{u_3}+\Delta x,\qquad y=y_p-c\,\frac{u_2}{u_3}+\Delta y$$
Written out, $u_1=R_{11}D_X+R_{21}D_Y+R_{31}D_Z$, $u_2=R_{12}D_X+R_{22}D_Y+R_{32}D_Z$, $u_3=R_{13}D_X+R_{23}D_Y+R_{33}D_Z$. $\Delta x,\Delta y$: distortion (A.8).

Partials. With
$$J=\frac{\partial(x,y)}{\partial\mathbf u}=\begin{bmatrix}-c/u_3&0&c\,u_1/u_3^2\\0&-c/u_3&c\,u_2/u_3^2\end{bmatrix}$$

| Unknown | $\partial(x,y)$ |
|---|---|
| $\mathbf X$ | $J R^T$ |
| $\mathbf X_0$ | $-J R^T$ |
| $\omega$ | $-J R^T(\mathbf e_x\times\mathbf D)$ |
| $\varphi$ | $-J R^T\big((0,\cos\omega,\sin\omega)\times\mathbf D\big)$ |
| $\kappa$ | $J\,(u_2,\,-u_1,\,0)^T$ |
| $\boldsymbol\delta$ of A.3 (instead of the three angles) | $J\,[\mathbf u]_\times$ |
| $c$ | $(-u_1/u_3,\ -u_2/u_3)$ |
| $x_p$; $y_p$ | $(1,0)$; $(0,1)$ |

Inverse, for a known height $Z$, from distortion-free $x,y$:
$$\mathbf w=R\,(x-x_p,\ y-y_p,\ -c)^T,\qquad\lambda=\frac{Z-Z_0}{w_3},\qquad\mathbf X=\mathbf X_0+\lambda\mathbf w,\quad\lambda>0$$
On a height model: start with the mean height, interpolate $Z$ at the point found, repeat until $Z$ changes by less than 0.1 mm or a tenth of the grid's accuracy; about $\log(\text{tolerance})/\log(\tan\tau\tan i)$ steps, $\tau$ ray angle from the vertical, $i$ terrain slope. It fails where $\tan\tau\tan i\ge1$: then walk along the ray from above and bisect.

**Constants.** None.

**Accuracy and limits.** Exact for a central projection. Refraction bends the ray: for drones below 120 m it is far below a tenth of a pixel; for high aircraft it must be applied. Earth curvature is no correction when the object frame is Cartesian.

**Numerical care.** Subtract a local origin first: grid coordinates of $5\cdot10^6$ m cost seven digits. Check $u_3<0$: a point behind the camera gives a plausible image position.

**Example (derived).** $c=35$ mm, $x_p=0.010$, $y_p=-0.020$ mm, $R$ of A.2, $\mathbf X_0=(1000,2000,620)$, $\mathbf X=(1080,2050,110)$ m.
$\mathbf u=(61.374304579,\,-9.503162081,\,-514.920270185)$; $x=4.181715088$ mm, $y=-0.665945969$ mm.

| | $x$ | $y$ | unit |
|---|---|---|---|
| $\partial X,\partial Y,\partial Z$ | 51.573965997, 43.287281980, 12.333885056 | −43.565828159, 52.161136890, −1.720018447 | µm/m |
| $\partial\omega,\partial\varphi,\partial\kappa$ | −0.022693208, 0.027241948, −0.000645946 | −0.026516179, −0.022564208, −0.004171715 | m/rad |
| $\partial\delta_1,\partial\delta_2,\partial\delta_3$ | 0.000076992, 0.035497234, −0.000645946 | −0.035011921, −0.000076992, −0.004171715 | m/rad |

Back with $Z=110$: $\lambda=14712.0077196$, $\mathbf X=(1080.000000,2050.000000,110.000000)$.
**Second route.** Central differences of the projection (step 1 mm, $10^{-6}$ rad) give all these values to $10^{-9}$ relative.

**Sources.** Equations: [ROT] (with $M=R^T$), [PXI] equations 2 and 3. Partials: derivation.

## A.7 Interior orientation: pixels, principal point

**Purpose.** Pixel position to image coordinates in millimetres and back.

**Inputs and outputs.** Column and row to $x,y$ (m on the sensor); $w,h$ size in pixels, pitch $p$.

**Symbols.** $C,W$: column and row in the **corner** convention (upper left corner of the image is (0,0), first pixel centre (0.5,0.5)), row down.

**Formulas.**
$$x=(C-w/2)\,p,\qquad y=(h/2-W)\,p;\qquad C=w/2+x/p,\quad W=h/2-y/p$$
Here $x_p,y_p$ is the principal point in the same frame; the reduced coordinates are $x-x_p$, $y-y_p$. Pixel centre convention: $C_0=C-\frac12$, $W_0=W-\frac12$.
$c$ in pixels is $c/p$. Resampling an image by a factor $s$ in the corner convention multiplies $C,W,c/p,c_x,c_y$ by $s$; in the centre convention $c_{x}'=s(c_x+\frac12)-\frac12$. Dimensionless distortion coefficients stay. Cropping subtracts the offset from $c_x,c_y$ only.
Scanned film: measured fiducial marks to their calibrated positions by an affine transformation, `03-adjustment.md` I.9.

**Constants.** None. $p$ from the sensor data sheet; only $c/p$ enters the geometry of the block, an error of $p$ alone changes no ground coordinate.

**Accuracy and limits.** The focal length in EXIF is rounded and is only a start value; the 35 mm equivalent is worse: $c\approx f_{35}\cdot d/43.27$ mm, $d$ the sensor diagonal ($43.27=\sqrt{36^2+24^2}$).

**Numerical care.** Name the convention in every variable. A turned image (EXIF orientation) must be turned before or never, not in between.

**Example (derived).** $x,y$ of A.6, $w=8192$, $h=5460$, $p=4.4$ µm: $C=5046.389793$, $W=2881.351357$; centre convention 5045.889793, 2880.851357.
**Second route.** $(5046.389793-4096)\cdot0.0044=4.181715$ mm.

**Sources.** [MS] p. 115 and [CV] for the two conventions; [CV] (scaling of $f,c$, coefficients unchanged); half-pixel rule of the centre convention: derivation.

## A.8 Brown-Conrady distortion

**Purpose.** Models radial distortion and the distortion from badly centred lens elements.

**Inputs and outputs.** Ideal normalised $a,b$ to distorted $a',b'$, or measured millimetres to corrected millimetres.

**Symbols.** $k_i$ radial, $p_i$ tangential (decentring) coefficients; $g=1+k_1r^2+k_2r^4+k_3r^6$ ($+k_4r^8$); $g'=dg/d(r^2)=k_1+2k_2r^2+3k_3r^4$ ($+4k_4r^6$).

**Formulas.** *Form 1, ideal to distorted* (OpenCV; Metashape and Pix4D after the renaming of A.5), $r^2=a^2+b^2$:
$$a'=a\,g+2p_1ab+p_2(r^2+2a^2),\qquad b'=b\,g+p_1(r^2+2b^2)+2p_2ab$$
OpenCV's long form divides $g$ by $1+k_4r^2+k_5r^4+k_6r^6$ (there $k_4$ to $k_6$ are other quantities) and adds thin prism terms $s_1r^2+s_2r^4$ to $a'$ and $s_3r^2+s_4r^4$ to $b'$.

Partials of form 1:
$$\frac{\partial(a',b')}{\partial(a,b)}=\begin{bmatrix}g+2a^2g'+2p_1b+6p_2a&2abg'+2p_1a+2p_2b\\2abg'+2p_1a+2p_2b&g+2b^2g'+6p_1b+2p_2a\end{bmatrix}$$
$\partial a'/\partial k_i=a\,r^{2i}$, $\partial b'/\partial k_i=b\,r^{2i}$; $\partial(a',b')/\partial p_1=(2ab,\ r^2+2b^2)$; $\partial(a',b')/\partial p_2=(r^2+2a^2,\ 2ab)$.

Inverse of form 1, no closed form. *Newton*: start $(a',b')$, solve the $2\times2$ system with the matrix above, stop when the step is below $10^{-14}$; 3 to 5 steps. *Fixed point*: $a\leftarrow(a'-2p_1ab-p_2(r^2+2a^2))/g$, same for $b$; about one digit or a little more per step.

*Form 2, measured to corrected* (calibration reports, Australis), in mm from the principal point, $\bar x=x_m-x_p$, $\bar y=y_m-y_p$, $r^2=\bar x^2+\bar y^2$:
$$x=\bar x(1+K_1r^2+K_2r^4+K_3r^6)+P_1(r^2+2\bar x^2)+2P_2\bar x\bar y,\quad y=\bar y(1+K_1r^2+K_2r^4+K_3r^6)+P_2(r^2+2\bar y^2)+2P_1\bar x\bar y$$
The older decentring form has a profile and one angle: replace the $P$ terms by $-(P_1r^2+P_2r^4)\sin\phi_0$ in $x$ and $+(P_1r^2+P_2r^4)\cos\phi_0$ in $y$.
Units: $K_i$ in mm$^{-2i}$, $P_i$ in mm$^{-1}$. Normalised by $c$: $K_ic^{2i}$, $P_ic$, still in the direction of form 2.

Form 2 to form 1 or back: evaluate one exactly on a grid over the image (for example $20\times20$), fit the coefficients of the other by linear least squares with the partials in $k_i,p_i$, and report the largest residual. The leading term changes sign, $k_1\approx-K_1c^2$.

*Focal length traded against distortion*: $c$ and $k_1$ are correlated. Any factor $1+k_0$ on $c$ can be moved into $g$ by $c\to c(1+k_0)$, $k_i\to k_i/(1+k_0)$, tangential terms likewise. Compare two calibrations as whole curves in pixels, not coefficient by coefficient.

**Constants.** None.

**Accuracy and limits.** Good to 0.1 pixel or better for ordinary lenses. The polynomial is trustworthy only inside the radius covered by tie points. The mapping must rise all the way: $\frac{d}{dr}(r\,g)=g+2r^2g'>0$ up to the image corner; otherwise two rays share a pixel. OpenCV's text calls such a result a failed calibration.

**Numerical care.** In Newton keep $r$ inside the range where the mapping rises. Do not mix form 1 coefficients into form 2: the error is twice the distortion.

**Example (derived).** $k=(-0.12,0.045,-0.008)$, $p=(0.0006,-0.0004)$, $a=0.45$, $b=-0.30$: $r^2=0.2925$, $a'=0.435406423331$, $b'=-0.290173448888$.
Newton back: step 1 (0.44996277, −0.29997488), step 2 error $4.5\cdot10^{-5}$ removed, step 4 step size $9\cdot10^{-17}$: (0.45, −0.30). Fixed point: 0.449133649, 0.449948010, 0.449996878, and $10^{-14}$ at step 11.
Matrix of partials: 0.928339848, 0.026626654, 0.949878727.
**Second route.** Two different inversions return the start values to $10^{-14}$; central differences give the first column.

**Sources.** Form 1: [CV]; [MS] p. 116; [PXI] equation 6. Form 2: [ASP] sections Photometrix and Brown-Conrady, which name D.C. Brown's papers of 1966 and 1971 as origin; those were not readable. Partials, inversion, conversion: derivation.

## A.9 Fisheye models

**Purpose.** Lenses so wide that $a=\tan\theta$ grows without limit; some drones, 360° cameras.

**Inputs and outputs.** $\mathbf u_v=(X_c,Y_c,Z_c)$ in the frame $v$ of A.5 to pixels; back to a unit direction.

**Symbols.** $\varrho=\sqrt{X_c^2+Y_c^2}$; $\theta=\operatorname{atan2}(\varrho,Z_c)$ angle from the axis, 0 to $\pi$; $r_d$ image radius in units of the focal length.

**Formulas.** Ideal projections: equidistant $r_d=\theta$; equisolid $r_d=2\sin(\theta/2)$; stereographic $r_d=2\tan(\theta/2)$; orthographic $r_d=\sin\theta$; (perspective $r_d=\tan\theta$).

*OpenCV*: $\theta_d=\theta(1+k_1\theta^2+k_2\theta^4+k_3\theta^6+k_4\theta^8)$,
$$a'=\theta_d\frac{X_c}\varrho,\quad b'=\theta_d\frac{Y_c}\varrho,\quad C_0=f_x(a'+\alpha b')+c_x,\quad W_0=f_yb'+c_y$$
[ASP] uses the same polynomial and then one of the ideal projections with $\theta_d$ in place of $\theta$.

*Metashape*: with $x=\theta X_c/\varrho$, $y=\theta Y_c/\varrho$, so $r=\theta$; then form 1 of A.8 with $K_1$ to $K_4$ and the $P$ terms. With $P=0$, $B=0$ it is OpenCV's model with the same four coefficients.

*Pix4D* (its frame right, up, back): $\theta_n=\frac2\pi\operatorname{atan}(\varrho/Z')$ scaled to $[0,1)$; $\rho=\theta_n+p_2\theta_n^2+p_3\theta_n^3+p_4\theta_n^4$ (even and odd powers);
$$\begin{bmatrix}x_d\\y_d\end{bmatrix}=\begin{bmatrix}C&D\\E&F\end{bmatrix}\begin{bmatrix}\rho X'/\varrho\\\rho Y'/\varrho\end{bmatrix}+\begin{bmatrix}c_x\\c_y\end{bmatrix},\qquad f=\frac{2C}\pi$$
The page writes $\operatorname{atan}(\varrho/Z')$ and $\theta_n\in[0,1)$ although $Z'<0$ in front of the camera in its own frame: take $|Z'|$. The sign of the image axes is therefore not settled by the page; test with one image.

Back (OpenCV): $\theta_d=\sqrt{a'^2+b'^2}$; Newton for $\theta$, start $\theta_d$, derivative $1+3k_1\theta^2+5k_2\theta^4+7k_3\theta^6+9k_4\theta^8$; stop at $10^{-14}$, 3 to 5 steps. Direction $(\sin\theta\,a'/\theta_d,\ \sin\theta\,b'/\theta_d,\ \cos\theta)$.

Partials for an adjustment: with $\theta_d'=d\theta_d/d\theta$, $\varrho^2+Z_c^2=d^2$: $\partial\theta/\partial(X_c,Y_c,Z_c)=\big(\frac{X_cZ_c}{\varrho d^2},\frac{Y_cZ_c}{\varrho d^2},-\frac{\varrho}{d^2}\big)$ and
$$\partial a'=\frac{X_c}\varrho\theta_d'\,\partial\theta+\theta_d\Big(\frac{Y_c^2}{\varrho^3},-\frac{X_cY_c}{\varrho^3},0\Big),\quad\partial b'=\frac{Y_c}\varrho\theta_d'\,\partial\theta+\theta_d\Big(-\frac{X_cY_c}{\varrho^3},\frac{X_c^2}{\varrho^3},0\Big)$$

**Constants.** $\pi$.

**Accuracy and limits.** Valid beyond 90° in the OpenCV form with atan2. A fisheye pixel near the edge covers more ground: predict accuracy with the direction, not with one GSD.

**Numerical care.** For $\varrho<10^{-9}d$ set $a'=X_c/Z_c$, $b'=Y_c/Z_c$.

**Example (derived).** $\mathbf u_v=(1.2,-0.5,0.8)$, $k=(0.02,-0.005,0.001,-0.0002)$: $\varrho=1.3$, $\theta=1.019141344266$ (58.392497758°), $\theta_d=1.035719461593$, $a'=0.956048734$, $b'=-0.398353639$. With $f=1100$, $c=(2000,1500)$: pixel (3051.653607, 1061.810997). Newton back: 1.019147317563, 1.019141344267, 1.019141344266.
Pix4D polynomial, $p=(0.01,-0.03,0.005)$: $\theta_n=0.648805530597$, $\rho=0.645707591736$.
**Second route.** Newton returns $\theta$; $\sqrt{a'^2+b'^2}=\theta_d$.

**Sources.** [CV] fisheye section; [ASP]; [MS] p. 116; [PXI] equations 8–12. Partials: derivation.

## A.10 Rolling shutter, in outline

**Purpose.** Cameras that read the image line by line see each line from another place.

**Inputs and outputs.** Row $W$ of a point, readout time $\tau_r$ (s), velocity $\mathbf v$ (m/s, frame $E$), rotation rate $\boldsymbol\Omega$ (rad/s, camera frame). Out: pose of that row.

**Symbols.** $h$ number of rows; $t$ time since the first row.

**Formulas.** $t=\tau_rW/h$. $\mathbf X_0(t)=\mathbf X_0(0)+\mathbf v\,t$, $R(t)=R(0)\,R(\boldsymbol\Omega t)$; then A.6 with this pose. In an adjustment take $W$ from the measured point, so no iteration is needed. Linear model of the maker of [VAU]: only $\mathbf v$, three more unknowns per image, rotation taken as constant. Partials: $\partial(x,y)/\partial\mathbf v=-t\,JR^T$, $\partial(x,y)/\partial\boldsymbol\Omega=t\,J[\mathbf u]_\times$.
Largest shift in pixels if nothing is modelled: $v\,\tau_r/G$. Flown along the image columns over flat ground it looks like a change of scale in one direction, and with constant speed part of it is taken up wrongly by $c$ and by the heights.

**Constants.** Readout times estimated in [VAU]: 30 ms for three DJI cameras of 2016; about 2 ms for the curtain of a single-lens reflex camera.

**Accuracy and limits.** Constant velocity in the readout. [VAU] found that height errors at 20 check points dropped from 56 to 6 cm for one drone when the model was used (its table 2; the columns of that table are damaged in the file, the statement in its text is: errors within 2 GSD in plan and 2 to 3 GSD in height with the model). A camera with a mechanical or global shutter is still the better choice for survey work.

**Numerical care.** $\mathbf v$ is nearly inseparable from $\mathbf X_0(0)$ when all points lie at one height: refer the pose to the **middle** row, $t=\tau_r(W/h-\frac12)$, and give $\mathbf v$ a weight from the GNSS track.

**Example (derived).** $v=8$ m/s, $\tau_r=30$ ms, $H=100$ m, $c=3666$ pixels: the camera moves 0.240 m during readout; $G=0.027277687$ m; shift 8.7984 pixels between first and last row, 4.3992 in the middle row.
**Second route.** $vc\tau_r/H=8\cdot3666\cdot0.03/100=8.7984$.

**Sources.** [VAU] section 2 and tables 1, 2; the mathematical paper it points to (ISPRS Annals III-3, 2016, 139–146) is over the size limit and was read in abstract only. Partials: derivation.

## A.11 Ground sample distance, scale, overlap, flight plan

**Purpose.** From the wanted pixel size on the ground to height, line spacing, trigger distance and number of images.

**Inputs and outputs.** $c,p$ (m), $w$ pixels across the line, $h_p$ pixels along the line, wanted $G$ (m), forward overlap $q_f$, side overlap $q_s$ (0 to 1), area length $L_A$ along the lines and width $W_A$ (m), speed $v$ (m/s). Out: $H$ (m), $B$, line spacing $S$ (m), counts, time between images (s).

**Symbols.** Scale number $m_b=H/c$ (both in m).

**Formulas.**
$$G=\frac{pH}c,\quad H=\frac{Gc}p,\quad\text{footprint }wG\times h_pG,\quad B=h_pG(1-q_f),\quad S=wG(1-q_s)$$
$$n_{\text{lines}}=\Big\lceil\frac{W_A}S+1\Big\rceil,\quad n_{\text{images per line}}=\Big\lceil\frac{L_A}B+1\Big\rceil+n_{\text{extra}},\quad\Delta t=\frac Bv,\quad\text{base-to-height}=\frac BH$$
Images per ground point: $\frac1{1-q_f}$ along, $\frac1{1-q_s}$ across, product of both inside the block. $n_{\text{extra}}$: usual are two beyond each end. Motion blur in pixels $v\,t_{\exp}/G$; keep below 0.5 to 1.
Terrain: with height range $\pm\Delta H$ about the mean, $G$ varies by $1\pm\Delta H/H$, and the overlap at a high point is
$$q'=1-(1-q)\frac{H}{H-\Delta H}$$
Oblique ray at angle $\tau$ from the vertical, flat ground, camera pointing along the ray: GSD $\frac{pH}{c\cos\tau}$ across and $\frac{pH}{c\cos^2\tau}$ in the direction of tilt. For a pixel of a **vertical** image $G=pH/c$ everywhere.

**Constants.** 1 mile = 5280 ft; 1 knot = 1852 m/h exactly.

**Accuracy and limits.** Flat ground and vertical images. Usual overlaps in [PSU]: 60 % forward and 30 % side for crewed flights; at least 70 % and 40 % for small drones. Automatic matching blocks are commonly flown with more.

**Numerical care.** Round $S$ and $B$ **down** and the counts up. Overlap is to be kept at the highest ground, GSD at the lowest.

**Example 1 (published, recomputed) [PSU].** Area 20 × 13 miles, $G=1$ ft, array 12 000 × 7 000, $c=100$ mm, $p=10$ µm, 60 % and 30 %, 150 knots taken as 172.5 mph, lines along the long side, four extra images per line. $S=8400$ ft, $n=9.171\to10$ lines; $B=2800$ ft, $37.714+1+4\to43$ images per line, 430 in all; $H=10\,000$ ft; $\Delta t=11.067$ s; footprint 1928.37 acres.
**Example 2 (derived).** $G=15$ mm, $c=35$ mm, $p=4.4$ µm, 8192 × 5460, 80 % and 70 %, 600 × 400 m, 8 m/s: $H=119.318182$ m, $m_b=3409.09$, footprint 122.880 × 81.900 m, $B=16.380$ m, $S=36.864$ m, 12 lines, 38 images each without extra ones, $\Delta t=2.0475$ s, $B/H=0.13728$; blur at 1/1000 s: 0.53 pixel.
**Second route.** $wG=w p H/c=8192\cdot0.0044\cdot119.318182/35=122.880$.

**Sources.** [PSU]; terrain, oblique and blur formulas: derivation.

## A.12 Predicted accuracy of a flight

**Purpose.** Expected standard deviation of a ground point before the flight.

**Inputs and outputs.** $H,B,c$; $\sigma_x$ standard deviation of an image coordinate (same unit as $c$); number and place of the rays. Out: $\sigma_X,\sigma_Y,\sigma_Z$ (m).

**Symbols.** $\sigma_{px}=\sqrt2\,\sigma_x$ for the parallax $p_x=x_1-x_2$; $b_i$ position of image $i$ along the strip relative to the foot of the point.

**Formulas.** *Normal case*, two vertical images: $H=cB/p_x$, so
$$\sigma_Z=\frac{H^2}{cB}\sigma_{px}=\frac HB\cdot\frac Hc\cdot\sqrt2\,\sigma_x,\qquad\sigma_X^2\approx\Big(\frac Hc\sigma_x\Big)^2\frac12+\Big(\frac{x_m}c\sigma_Z\Big)^2,\qquad\sigma_Y^2\approx\Big(\frac Hc\sigma_x\Big)^2\frac12+\Big(\frac{y}c\sigma_Z\Big)^2$$
$x_m$ the mean of the two $x$. In words, with $\sigma_x=s$ pixels: plan $s\,G/\sqrt2$, height $\sqrt2\,s\,G\,H/B$.

*Any number of vertical images* on one line at the same height, orientation without error, small $y$: with $N=\sum A_i^TA_i/\sigma_x^2$ and $A_i=JR^T$ (A.6),
$$\sigma_Z=\frac{H^2}{c}\,\frac{\sigma_x}{\sqrt{\sum(b_i-\bar b)^2}},\qquad\sigma_Y=\frac Hc\frac{\sigma_x}{\sqrt n},\qquad\sigma_X=\frac Hc\sigma_x\sqrt{\frac1n+\frac{\bar b^2}{\sum(b_i-\bar b)^2}}$$
*General case*: $\Sigma_{\mathbf X}=\sigma_x^2\big(\sum_iR_iJ_i^TJ_iR_i^T\big)^{-1}$ over the planned images that see the point.

*Total*: add the block and the control:
$$\sigma_{\text{total}}^2=\sigma_{\text{ray}}^2+\sigma_{\text{orientation}}^2+\sigma_{\text{control}}^2$$
$\sigma_{\text{orientation}}$ comes from a simulated bundle adjustment (`03-adjustment.md` L.2 with the rows of A.6). It is often the largest term, above all in height with a camera calibrated on the job.

**Constants.** None.

**Accuracy and limits.** $\sigma_x$: about 0.1 to 0.3 pixel for targets, 0.3 to 1 pixel for natural tie points (working values, to be replaced by the block's own $\hat\sigma_0$). What is found in practice: about 1 to 2 GSD in plan and 2 to 3 GSD in height at check points [VAU]. Below one GSD in height do not promise anything without a test.

**Numerical care.** Neighbouring images with 80 % overlap have a poor base; the strength lies in the outermost pair. Do not use $B$ of neighbours in the normal case formula for a multi-image block.

**Example (derived).** Flight of A.11, $\sigma_x=0.5$ pixel $=2.2$ µm. Two neighbours ($B=16.38$ m): $\sigma_Z=77.26$ mm (5.15 GSD). Two images 49.14 m apart: $\sigma_Z=25.754$ mm, $\sigma_X=\sigma_Y=5.303$ mm for a point half way. Five images at $-32.76,\dots,+32.76$ m: $\sigma_Z=17.276$ mm (1.15 GSD), $\sigma_X=\sigma_Y=3.354$ mm.
**Second route.** The $3\times3$ inverse of $\sum A_i^TA_i$ gives 5.3033, 25.7542 and 3.3541, 17.2764 mm.

**Sources.** Derivation from A.6 by the law of propagation (`03-adjustment.md` A.4); practice values: [VAU].

## A.13 Relief displacement

**Purpose.** Why a roof does not lie over its foot in an image; heights from a single image; lean in an orthophoto.

**Inputs and outputs.** $r_t$ image distance from the **nadir point** to the top (mm); $\Delta h$ height of the object above the datum plane (m); $H$ height of the camera above the same plane (m). Out: displacement $d$ (mm), outwards from the nadir point.

**Symbols.** $r_b$ image distance of the foot; $D$ ground distance from the camera's foot point (m).

**Formulas.**
$$r_b=\frac{cD}H,\quad r_t=\frac{cD}{H-\Delta h},\quad d=r_t-r_b=\frac{r_t\,\Delta h}H,\qquad\Delta h=\frac{dH}{r_t}$$
With the foot instead: $d=r_b\Delta h/(H-\Delta h)$. In an orthophoto made on the ground surface, a point $\Delta h$ above it is drawn too far out by
$$\Delta D=\frac{D\,\Delta h}{H-\Delta h}=\Delta h\tan\tau$$
An error $\delta z$ of the height model moves the orthophoto by $\delta z\tan\tau$ ($\tau$ angle of the ray from the vertical).

**Constants.** None.

**Accuracy and limits.** Exact for a vertical image. In a tilted image relief still displaces radially from the nadir point, not from the principal point, but the size formula holds only for the vertical one: use A.6. $\sigma_{\Delta h}\approx\frac H{r_t}\sigma_d$.

**Numerical care.** Mixing $r_t$ and $r_b$ gives an error of the factor $1-\Delta h/H$.

**Example 1 (published, recomputed) [SOT].** $d=3$ mm, $r_t=50$ mm, $H=1200$ m: $\Delta h=72$ m.
**Example 2 (derived).** $c=35$ mm, $H=119.318182$ m, $D=40$ m, $\Delta h=12$ m: $r_b=11.733333$, $r_t=13.045320$, $d=1.311986$ mm; lean in the orthophoto 4.472681 m.
**Second route.** $13.045320\cdot12/119.318182=1.311986$; $13.045320/35\cdot119.318182-40=4.472681$.

**Sources.** [SOT]; orthophoto lean: derivation.

---
