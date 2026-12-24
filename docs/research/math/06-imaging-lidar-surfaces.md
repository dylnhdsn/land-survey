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
| B.1 | Space resection from three points | done | 1 | – |
| B.2 | Space resection by least squares | done | 1 | – |
| B.3 | Intersection | done | 1 | – |
| B.4 | Essential and fundamental matrix | done | 1 | – |
| B.5 | Eight-point; five-point in outline | done; Nistér's paper not readable | 1 | – |
| B.6 | 3D similarity transformation | done; closed form in `03-adjustment.md` I.10 | 1 | – |
| B.7 | Bundle block: observations, normal equations | done; simulation and exact test | 2 | – |
| B.8 | Schur complement, Levenberg-Marquardt | done | 1 | – |
| B.9 | Gauge freedom | done | 1 | – |
| B.10 | Self-calibration and correlations | done; simulation and exact test | 2 | – |
| B.11 | Control and check points as observations | done | 1 | – |
| B.12 | GNSS-assisted and direct georeferencing | done | 1 | – |
| B.13 | Covariance of tie points | done | 1 | – |
| B.14 | Number and place of control points | partial: no confirmed number per area | 2 | 1 |
| B.15 | Accuracy assessment with check points | done | 2 | 1 |
| C.1 | Semi-global matching, in outline | done | 1 | – |
| C.2 | Epipolar rectification, disparity to depth | done | 1 | – |
| C.3 | Orthorectification | done | 1 | – |
| C.4 | Surface model and terrain model | done | 1 | – |
| C.5 | Error propagation to a 3D point | done | 1 | – |
| D.1 | Georeferencing of a moving scanner | done | 1 | – |
| D.2 | Error budget of lidar points | done | 2 | 1 |
| D.3 | Boresight calibration, strip adjustment | done; simulation and exact test | 2 | – |
| D.4 | Terrestrial scanner: instrument errors | done | 1 | – |
| D.5 | Registration by targets | done | 1 | – |
| D.6 | ICP, point to point and point to plane | done | 1 | – |
| D.7 | Chain of scans, network of stations | done | 1 | – |
| D.8 | Planes, spheres, cylinders | done | 3 | – |
| D.9 | Ground filtering, in outline | done; cloth simulation from source code only | 1 | – |
| D.10 | LAS 1.4 and E57 | done; layout in the formats document | 1 | – |
| D.11 | Accuracy report for lidar | done | 1 | – |
| E.1 | Constrained Delaunay, safe predicates | done; two methods for constraints | 2 | – |
| E.2 | Height from a triangulation | done | 1 | – |
| E.3 | Inverse distance, bilinear, natural neighbour | done | 1 | – |
| E.4 | Kriging, in outline | done | 1 | – |
| E.5 | Contours, saddle, smoothing | done | 2 | – |
| E.6 | Slope and aspect | done | 2 | 2 |
| E.7 | Volumes and their uncertainty | done | 2 | 1 |
| E.8 | Profiles and cross sections | done | 1 | – |
| E.9 | Surface accuracy, Koppe and modern forms | done | 1 | – |
| F.1 | Edges and lines, segment detector | done (outline) | 1 | – |
| F.2 | RANSAC | done | 2 | 1 |
| F.3 | Building footprints | done; accuracy from 3 studies, steps from practice | 1 | – |
| F.4 | Kerb lines | done; accuracy from 2 studies, heights not tested | 1 | – |


Total: 57 entries, 56 done, 1 partial; 72 worked examples, 10 of them published, the others derived with a second route. What rests on weak evidence is in "Not confirmed" at the end.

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

All were read on **2026-12-24**. Entries cite the short name. Pages and manuals without an edition or year in their row name none; for them this date is the version.

| Key | Source | Terms |
|---|---|---|
| [PXR] | Pix4D, *Yaw, Pitch, Roll and Omega, Phi, Kappa angles and conversion*, January 2021. [PDF](https://data.pix4d.com/misc/KB/documents/Pix4D_Yaw_Pitch_Roll_Omega_to_Phi_Kappa_angles_and_conversion.pdf) | free to read, copyright kept |
| [PXI] | Pix4D, *How are the Internal and External Camera Parameters defined?*, equations 1–12 (images on the page), copyright line 2026. [Page](https://support.pix4d.com/hc/en-us/articles/202559089) | free to read, copyright kept |
| [OPF] | *Open Photogrammetry Format specification* 1.0.5, February 2024. [Calibrated cameras](https://pix4d.github.io/opf-spec/specification/calibrated_cameras.html), [input cameras](https://pix4d.github.io/opf-spec/specification/input_cameras.html) | public specification |
| [BH] | M. Bäumker, F.J. Heimes, *New calibration and computing method for direct georeferencing of image and scanner data using the position and angular data of an hybrid inertial navigation system*, OEEPE workshop, 2002. [Copy at Pix4D](https://data.pix4d.com/misc/KB/documents/New+Calibration+and+Computing+Method+for+Direct+Georeferencing+of+Image+and+Scanner+Data+Using.pdf) | free to read, copyright kept; **read in a copy that is not the publisher's or issuer's** |
| [MS] | Agisoft, *Metashape User Manual, Standard Edition, Version 2.2*, Appendix D, pp. 115–116. [PDF](https://www.agisoft.com/pdf/metashape_2_2_en.pdf) | free to read, copyright kept |
| [MSX] | *Metashape Expert Manual*, community project. Pages on [angles](https://photogrammetrycommunity.github.io/metashape-expert-manual/topics/scripting/ypr-rotation-conventions/) and [distortion](https://photogrammetrycommunity.github.io/metashape-expert-manual/workflow/camera-calibration/distortion-model-opencv-colmap/), both marked "unverified" by their authors | secondary witness only |
| [CV] | OpenCV 4.x documentation of module calib3d, read in its [source text](https://raw.githubusercontent.com/opencv/opencv/4.x/modules/calib3d/include/opencv2/calib3d.hpp) | Apache 2.0 |
| [ASP] | NASA Ames Stereo Pipeline documentation, chapter *Frame camera models*. [Page](https://stereopipeline.readthedocs.io/en/latest/pinholemodels.html) | open documentation of an Apache 2.0 program |
| [ROT] | J. Bethel, *Rotation matrices*, CE 503 slides, Purdue University, Fall 2005. [PDF](https://engineering.purdue.edu/~bethel/rot3.pdf) | free to read, no licence stated |
| [ESR] | Esri, *Orientation data coordinate system conventions*, ArcGIS Reality Studio 2025.2. [Page](https://doc.esri.com/en/arcgis-reality-studio/2025.2/help/coordinate-system-conventions.html) | free to read, copyright kept |
| [VAU] | J. Vautherin and others, *Photogrammetric accuracy and modeling of consumer cameras*, FIG Working Week 2017. [PDF](https://fig.net/resources/proceedings/fig_proceedings/fig2017/papers/ts02c/TS02C_vautherin_rutishauser_et_al_8517.pdf) | free to read, copyright kept |
| [PSU] | Q. Abdullah, GEOG 892, Penn State, pages [Geometry of Vertical Image](https://courses.ems.psu.edu/geog892/node/657) and [Designing a Flight Route](https://courses.ems.psu.edu/geog892/node/658) | figures marked CC BY-NC-SA 4.0 |
| [SOT] | University of Southampton, *Measuring Height*. [Page](https://generic.wordpress.soton.ac.uk/tda/?p=548) | free to read, no licence stated |
| [PN] | M. Persson, K. Nordberg, *Lambda Twist: an accurate fast robust perspective three point (P3P) solver*, ECCV 2018. [PDF](https://openaccess.thecvf.com/content_ECCV_2018/papers/Mikael_Persson_Lambda_Twist_An_ECCV_2018_paper.pdf) | open access copy of the CVF, copyright kept |
| [HAR] | R.M. Haralick, C. Lee, K. Ottenberg, M. Nölle, *Review and analysis of solutions of the three point perspective pose estimation problem*, Int. J. Computer Vision 13(3), 1994, 331–356. [Author copy](https://www.haralick.org/journals/three_point_perspective.pdf) | author copy, copyright kept |
| [UNC] | R. Azuma, M. Ward, *Space resection by collinearity*, UNC technical report 91-048, 1991. [PDF](https://techreports.cs.unc.edu/papers/91-048.pdf) | free to read, copyright kept |
| [HRT] | R.I. Hartley, *In defence of the 8-point algorithm*, conference version (ICCV), undated copy. [Author copy](https://users.cecs.anu.edu.au/~hartley/Papers/fundamental/ICCV-final/fundamental.pdf) | author copy, copyright kept |
| [HZ] | R. Hartley, A. Zisserman, *Multiple View Geometry in Computer Vision*, sample chapter on epipolar geometry, edition not named on the chapter. [Authors' site](https://www.robots.ox.ac.uk/~vgg/hzbook/hzbook1/HZepipolar.pdf) | free sample chapter, copyright kept |
| [MAR] | E. Martyushev, *An algorithmic solution to the five-point pose problem based on the Cayley representation of rotations*, arXiv 1105.3828, 2011. [PDF](https://arxiv.org/pdf/1105.3828) | open to read on arXiv |
| [TRI] | B. Triggs, P. McLauchlan, R. Hartley, A. Fitzgibbon, *Bundle adjustment: a modern synthesis*, 2000. [Record](https://inria.hal.science/inria-00548290v1); read in the [copy at Johns Hopkins](https://www.cs.jhu.edu/~misha/ReadingSeminar/Papers/Triggs00.pdf) | copyright kept; open deposit at HAL; **read in a copy that is not the publisher's or issuer's** |
| [ASPRS] | *ASPRS Positional Accuracy Standards for Digital Geospatial Data*, Edition 2, Version 2, 2024. [Copy, not from the issuer](https://cnig.gouv.fr/IMG/pdf/251007_gt_cnig_quadogeo_251007_2024_asprs_positional_accuracy_standards_edition2_version2.pdf) | copyright ASPRS, free to read; **read in a copy that is not the publisher's or issuer's** |
| [SAN] | E. Sanz-Ablanedo and others, *Accuracy of UAV and SfM photogrammetry survey as a function of the number and location of ground control points used*, Remote Sensing 10(10), 2018, 1606. [Abstract](https://doaj.org/article/cd53e85a2e5c478784ad7a4489f44d0d) | open access; only the abstract was readable |
| [SGM] | H. Hirschmüller, *Semi-Global Matching – Motivation, Developments and Applications*, Photogrammetric Week 2011, 173–184. [PDF](https://elib.dlr.de/73119/1/180Hirschmueller.pdf) | author's institute, copyright kept |
| [GLE] | C. Glennie, *Rigorous 3D error analysis of kinematic scanning LIDAR systems*, J. Applied Geodesy 1, 2007, 147–157. [Copy at OpenTopography](https://cloud.sdsc.edu/v1/AUTH_opentopography/www/shortcourses/09SCEC_course/reprints/Glennie_JAG_1-3_147-157.pdf) | course reprint, copyright kept; **read in a copy that is not the publisher's or issuer's** |
| [LI6] | D. Lichti, M. Licht, *Experiences with terrestrial laser scanner modelling and accuracy assessment*, ISPRS Commission V Symposium, Dresden 2006. [PDF](https://www.isprs.org/proceedings/XXXVI/part5/paper/LICH_614.pdf) | ISPRS archives, free to read |
| [LI9] | D. Lichti, *The impact of angle parameterisation on terrestrial laser scanner self-calibration*, ISPRS Laser Scanning 2009, 171–176. [PDF](https://www.isprs.org/proceedings/XXXVIII/3-W8/papers/171_laserscanning09.pdf) | ISPRS archives, free to read |
| [LOW] | K.-L. Low, *Linear least-squares optimization for point-to-plane ICP surface registration*, University of North Carolina TR04-004, 2004. [Author copy](https://comp.nus.edu.sg/~lowkl/publications/lowk_point-to-plane_icp_techrep.pdf) | author copy, copyright kept |
| [SHK] | C. Shakarji, *Least-squares fitting algorithms of the NIST algorithm testing system*, J. Res. NIST 103(6), 1998, 633–641. [PDF](https://nvlpubs.nist.gov/nistpubs/jres/103/6/j36sha.pdf) | work of the United States government |
| [AXE] | P. Axelsson, *DEM generation from laser scanner data using adaptive TIN models*, Int. Archives of Photogrammetry XXXIII B4, 2000, 110–117. [PDF](https://www.isprs.org/proceedings/XXXIII/congress/part4/111_XXXIII-part4.pdf) (scan) | ISPRS archives, free to read |
| [CSF] | Source code *CSF*, files `Particle.cpp`, `Particle.h`, `Cloth.cpp`, `CSF.cpp`. [Repository](https://github.com/jianboqi/CSF) | Apache 2.0; commit d5952da of 11 September 2026, the newest on the date above; nothing copied |
| [SHW] | J.R. Shewchuk, *Adaptive precision floating-point arithmetic and fast robust geometric predicates*, 1997. [Author copy](https://people.eecs.berkeley.edu/~jrs/papers/robustr.pdf) | author copy, copyright kept |
| [ESN] | Esri, *How Natural Neighbor works*, ArcGIS Pro 2.8. [Page](https://pro.arcgis.com/en/pro-app/2.8/tool-reference/spatial-analyst/how-natural-neighbor-works.htm) | free to read, copyright Esri |
| [ESS] | Esri, *How Slope works*, ArcMap. [Page](https://desktop.arcgis.com/en/arcmap/latest/tools/spatial-analyst-toolbox/how-slope-works.htm) | free to read, copyright Esri |
| [ESA] | Esri, *How Aspect works*, ArcMap. [Page](https://desktop.arcgis.com/en/arcmap/latest/tools/spatial-analyst-toolbox/how-aspect-works.htm) | free to read, copyright Esri |
| [KGS] | G. Bohling, *Introduction to geostatistics*, Kansas Geological Survey Open File Report 2007-26. [PDF](https://www.kgs.ku.edu/Publications/OFR/2007/KGSOFR2007-26.pdf) | state agency report, free to read |
| [WSP] | L. Dunlap, J. Spinazola, *Interpolating water-table altitudes in west-central Kansas using kriging techniques*, USGS Water-Supply Paper 2238, 1984. [PDF](https://pubs.usgs.gov/wsp/2238/report.pdf) | work of the United States government |
| [WIK] | *Fundamentals of Transportation/Earthwork*, Wikibooks. [Page](https://en.wikibooks.org/wiki/Fundamentals_of_Transportation/Earthwork) | CC BY-SA |
| [KOP] | *Koppe Accuracy*, Cartography Playground. [Page](https://cartography-playground.gitlab.io/playgrounds/koppe-accuracy) | free to read |
| [KAR] | W. Karel, N. Pfeifer, C. Briese, *DTM quality assessment*, ISPRS Commission II Symposium, Vienna 2006, 7. [PDF](https://www.isprs.org/proceedings/XXXVI/part2/pdf/karel.pdf) | ISPRS archives, free to read |
| [KRA] | K. Kraus and others, *Quality measures for digital terrain models*, ISPRS Congress 2004. [PDF](https://www.isprs.org/proceedings/XXXV/congress/comm2/papers/107.pdf) | ISPRS archives, free to read |
| [LSD] | R. Grompone von Gioi and others, *LSD: a line segment detector*, Image Processing On Line 2, 2012, 35–55. [PDF](https://www.ipol.im/pub/art/2012/gjmr-lsd/article.pdf) | free to read, licence on the journal's page |
| [RAN] | M. Fischler, R. Bolles, *Random sample consensus*, Comm. ACM 24(6), 1981. [Institute copy](https://www.sri.com/wp-content/uploads/2021/12/ransac-publication.pdf) | copy of SRI, copyright kept |
| [ZOR] | S. Zorzi and others, *Machine-learned regularization and polygonization of building segmentation masks*, arXiv 2007.12587. [Abstract](https://arxiv.org/abs/2007.12587) | only the abstract read |
| [P3D] | R. Sulzer and others, *The P³ dataset: pixels, points and polygons for multimodal building vectorization*, ISPRS Annals XI-2-2026, 349. [Abstract](https://isprs-annals.copernicus.org/articles/XI-2-2026/349/2026/) | open access; only the abstract read |
| [IBR] | S. Ibrahim, D. Lichti, *Curb-based street floor extraction from mobile terrestrial lidar point cloud*, ISPRS Archives XXXIX-B5, 2012, 193–198. [Abstract](https://isprs-archives.copernicus.org/articles/XXXIX-B5/193/2012/), [PDF](https://isprs-archives.copernicus.org/articles/XXXIX-B5/193/2012/isprsarchives-XXXIX-B5-193-2012.pdf) | publisher's copy, free to read |
| [HH8] | H. Hirschmüller, *Stereo processing by semi-global matching and mutual information*, accepted 2007 for IEEE PAMI (30(2), 2008, 328–341). [Author's institute](https://elib.dlr.de/55367/1/Stereo_Processing-Hirschm%C3%BCller.pdf) | accepted version, copyright IEEE |
| [JR] | M. James, S. Robson, *Mitigating systematic error in topographic models derived from UAV and ground-based image networks*, Earth Surface Processes and Landforms 39, 2014, 1413–1420. [UCL repository](https://discovery.ucl.ac.uk/id/eprint/1443475/1/esp3609.pdf) | open access, copyright the authors |
| [SKA] | J. Skaloud, P. Schaer, *Towards automated lidar boresight self-calibration*, ISPRS Mobile Mapping Technology, Padua 2007. [PDF](https://www.isprs.org/proceedings/XXXVI/5-C55/papers/skaloud_jan.pdf) | ISPRS archives, free to read |
| [BMK] | P. Besl, N. McKay, *A method for registration of 3-D shapes*, IEEE PAMI 14(2), 1992, 239–256. [Course copy at Stanford](https://graphics.stanford.edu/courses/cs164-09-spring/Handouts/paper_icp.pdf), not from the issuer | copyright IEEE; no free copy from authors or publisher found; **read in a copy that is not the publisher's or issuer's** |
| [GRI] | G. Grisetti and others, *A tutorial on graph-based SLAM*, IEEE Intelligent Transportation Systems Magazine 2(4), 2010. [Authors' institute](https://www.ipb.uni-bonn.de/wp-content/papercite-data/pdf/grisetti10titsmag.pdf) | author copy, copyright IEEE |
| [SHB] | J.R. Shewchuk, B. Brown, *Fast segment insertion and incremental construction of constrained Delaunay triangulations*, preprint of 4 May 2015 for Computational Geometry. [Author copy](https://people.eecs.berkeley.edu/~jrs/papers/inccdtj.pdf) | author copy, copyright kept |
| [RSB] | F. Rottensteiner and others, *The ISPRS benchmark on urban object classification and 3D building reconstruction*, ISPRS Annals I-3, 2012, 293–298. [PDF](https://isprs-annals.copernicus.org/articles/I-3/293/2012/isprsannals-I-3-293-2012.pdf) | publisher's copy, free to read |
| [KER] | T. Kersten and others, *UAV/UAS photogrammetry for use in cadastral surveying*, ISPRS Archives XLVIII-M-6-2025, 169. [PDF](https://isprs-archives.copernicus.org/articles/XLVIII-M-6-2025/169/2025/isprs-archives-XLVIII-M-6-2025-169-2025.pdf) | CC BY 4.0 |
| [MIR] | S. Mirzapour and others, *High-accuracy UAV photogrammetry and GIS integration for 3D cadastral data generation*, Scientific Reports 16, 2026, 36183. [Page](https://www.nature.com/articles/s41598-026-66279-6) | open access, Creative Commons licence, terms on the page |
| [VZ] | G. Vosselman, L. Zhou, *Detection of curbstones in airborne laser scanning data*, ISPRS Archives XXXVIII-3/W8, 2009. [PDF](https://www.isprs.org/proceedings/XXXVIII/3-W8/papers/p42.pdf) | publisher's copy, free to read |
| [VIL] | J. Villanueva, A. Blanco, *Optimization of ground control point configuration for UAV survey using structure from motion*, ISPRS Archives XLII-4/W12, 2019, 167–174. [Abstract](https://isprs-archives.copernicus.org/articles/XLII-4-W12/167/2019/) | CC BY 4.0; only the abstract read |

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
**Second route.** The angle of the whole rotation, from the trace: $\cos\theta=(0.5+0.453154+0.906308-1)/2=0.429731$; from the two half angles (axes at right angles): $2(\cos12.5°\cos30°)^2-1=0.429731$.

**Sources.** [PXR] equations 1 and 4; [BH] section 2; [ROT]. Not checked against the publisher's copy: [BH].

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

**Sources.** [PXR] equations 4 and 10; [PXI] equation 1; [BH] section 3 and table 1; [ESR]; derivatives: derivation. Not checked against the publisher's copy: [BH].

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

**Sources.** [PXR] equations 1–11; [BH] sections 2 and 4; [OPF] (same product for yaw, pitch, roll); short form with $R_z(-\psi)$: derivation. Not checked against the publisher's copy: [BH].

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

# B. Orientation and adjustment

Sign of residuals and normal equations as in `03-adjustment.md`: $v=A\,dx-l$, $l=\text{observed}-\text{computed}$. $J$, $\mathbf u$, $\boldsymbol\delta$ are those of A.6. Image coordinates here are free of distortion and reduced to the principal point, unless B.7 or B.10 says otherwise.

## B.1 Space resection from three points, closed form

**Purpose.** Pose of one image from three known points, without start values; the minimal solver inside RANSAC (F).

**Inputs and outputs.** $\mathbf X_i$ (m) and unit directions $\mathbf y_i$, $i=1,2,3$, from $(x_i,y_i,-c)$ normalised. Out: up to four poses $(R,\mathbf X_0)$; a fourth point chooses.

**Symbols.** $\lambda_i>0$ distances from the projection centre (m); $a_{ij}=|\mathbf X_i-\mathbf X_j|^2$; $b_{ij}=\mathbf y_i\cdot\mathbf y_j$.

**Formulas.** Law of cosines, three times: $\lambda_i^2+\lambda_j^2-2b_{ij}\lambda_i\lambda_j=a_{ij}$. In matrix form $\boldsymbol\lambda^TM_{ij}\boldsymbol\lambda=a_{ij}$ with
$$M_{12}=\begin{bmatrix}1&-b_{12}&0\\-b_{12}&1&0\\0&0&0\end{bmatrix},\ M_{13}=\begin{bmatrix}1&0&-b_{13}\\0&0&0\\-b_{13}&0&1\end{bmatrix},\ M_{23}=\begin{bmatrix}0&0&0\\0&1&-b_{23}\\0&-b_{23}&1\end{bmatrix}$$
1. $D_1=M_{12}a_{23}-M_{23}a_{12}$, $D_2=M_{13}a_{23}-M_{23}a_{13}$; the wanted $\boldsymbol\lambda$ makes both forms zero.
2. One real root $g$ of $\det(D_1+gD_2)=c_3g^3+c_2g^2+c_1g+c_0=0$, with columns $\mathbf d_{ki}$ of $D_k$: $c_3=\det D_2$, $c_0=\det D_1$,
$$c_2=\mathbf d_{11}\!\cdot(\mathbf d_{22}\times\mathbf d_{23})+\mathbf d_{12}\!\cdot(\mathbf d_{23}\times\mathbf d_{21})+\mathbf d_{13}\!\cdot(\mathbf d_{21}\times\mathbf d_{22})$$
$$c_1=\mathbf d_{21}\!\cdot(\mathbf d_{12}\times\mathbf d_{13})+\mathbf d_{22}\!\cdot(\mathbf d_{13}\times\mathbf d_{11})+\mathbf d_{23}\!\cdot(\mathbf d_{11}\times\mathbf d_{12})$$
3. Eigenvalues of $D_0=D_1+gD_2$: $s_1>0$, $s_2\le0$, 0, with unit eigenvectors $\mathbf e_1,\mathbf e_2$. For each $s=\pm\sqrt{-s_2/s_1}$: $\mathbf n=\mathbf e_1-s\,\mathbf e_2$ and $\mathbf n\cdot\boldsymbol\lambda=0$, so $\lambda_1=w_0\lambda_2+w_1\lambda_3$, $w_0=-n_2/n_1$, $w_1=-n_3/n_1$.
4. With $\tau=\lambda_3/\lambda_2$ solve $A\tau^2+B\tau+C=0$ and keep real $\tau>0$:
$$A=(a_{13}-a_{12})w_1^2+2a_{12}b_{13}w_1-a_{12},\quad B=2a_{12}b_{13}w_0-2a_{13}b_{12}w_1-2w_0w_1(a_{12}-a_{13}),\quad C=a_{13}+(a_{13}-a_{12})w_0^2-2a_{13}b_{12}w_0$$
5. $\lambda_2=\sqrt{a_{23}/(\tau(\tau-2b_{23})+1)}$, $\lambda_3=\tau\lambda_2$, $\lambda_1=w_0\lambda_2+w_1\lambda_3$; keep $\lambda_1>0$.
6. $\mathbf z_1=\lambda_1\mathbf y_1-\lambda_2\mathbf y_2$, $\mathbf z_2=\lambda_1\mathbf y_1-\lambda_3\mathbf y_3$, $\mathbf q_1=\mathbf X_1-\mathbf X_2$, $\mathbf q_2=\mathbf X_1-\mathbf X_3$:
$$R^T=[\mathbf z_1,\mathbf z_2,\mathbf z_1\times\mathbf z_2]\,[\mathbf q_1,\mathbf q_2,\mathbf q_1\times\mathbf q_2]^{-1},\qquad\mathbf X_0=\mathbf X_1-\lambda_1R\,\mathbf y_1$$

The paper prints $C$ with "$a_{13}+a_{13}-a_{12}$" and, in the text before equation 16, $a_{12}$ where $a_{23}$ is meant. $C$ as given here follows from $\boldsymbol\lambda^T(a_{13}M_{12}-a_{12}M_{13})\boldsymbol\lambda=0$ and is confirmed by the residuals of the example.

**Constants.** None.

**Accuracy and limits.** No solution when the three points lie on one line. Unstable when the projection centre lies on or near the circular cylinder that stands on the circle through the three points, at right angles to their plane (the "dangerous cylinder"). No redundancy: never a final result, always followed by B.2.

**Numerical care.** Reduce $\mathbf X_i$ to a local origin. If $|n_1|$ is small, eliminate another $\lambda$. Improve $\boldsymbol\lambda$ by one or two Newton steps on the three cosine equations.

**Example (derived).** $c=35$ mm. Points (1080,2050,110), (930,2070,125), (1010,1905,102); images (4.171715, −0.645946), (−2.813759, 7.245405), (−5.828021, −5.152356) mm.
$a=(23125,\,25989,\,34154)$ m² for 12, 13, 23; $b=(0.956203738,\,0.952554079,\,0.936680298)$; $g=0.324793224$; $s_1=69375.0599$, $s_2=-42013.1865$.

| $\tau$ | $\lambda$ (m) | $\mathbf X_0$ (m) |
|---|---|---|
| 0.861558016 | 511.106804, 516.003353, 444.566825 | 1020.1132, 1747.5267, 517.6195 |
| 1.015305558 | 472.154084, 514.923495, 522.804686 | 1190.2901, 2055.5887, 569.0581 |
| 1.088906995 | 518.075183, 483.991325, 527.021539 | 936.7421, 2034.3271, 607.6278 |
| 1.043447747 | 518.652097, 504.801806, 526.734307 | **999.999592, 2000.000313, 619.999964** |

A fourth point (1060,1950,115), measured (−1.226650, −5.081364), is met by the last pose to $3\cdot10^{-7}$ mm and missed by the others by 0.04 mm or more.
**Second route.** The images were made with $\mathbf X_0=(1000,2000,620)$, $\omega,\varphi,\kappa=2°,-3°,40°$ and rounded to $10^{-6}$ mm; the pose comes back within 0.41 mm and 0.17″. The four $\boldsymbol\lambda$ fulfil the cosine equations to $10^{-10}$ m².

**Sources.** [PN] sections 3.1–3.7; dangerous cylinder and history (Grunert 1841, up to four solutions): [HAR].

## B.2 Space resection by least squares

**Purpose.** Pose of one image from any number of points, with its precision.

**Inputs and outputs.** $n\ge3$ points (4 or more for a check), $\sigma_x$. Out: $R,\mathbf X_0$, $\Sigma$, residuals.

**Symbols.** 6 unknowns $(d\mathbf X_0,\boldsymbol\delta)$.

**Formulas.** Rows for one point, $J$ and $\mathbf u$ at the current pose:
$$A_i=\big[-J_iR^T\ \ J_i[\mathbf u_i]_\times\big],\qquad l_i=\begin{bmatrix}x-x(\text{pose})\\y-y(\text{pose})\end{bmatrix},\qquad(A^TPA)\,dx=A^TPl$$
Update $\mathbf X_0\leftarrow\mathbf X_0+d\mathbf X_0$, $R\leftarrow R\,R(\boldsymbol\delta)$. Stop when $|d\mathbf X_0|<10^{-6}$ m and $|\boldsymbol\delta|<10^{-9}$; 4 to 6 steps. $\hat\sigma_0^2=v^TPv/(2n-6)$, $\Sigma=\hat\sigma_0^2(A^TPA)^{-1}$.
Start: B.1; or, for a near-vertical image, $\omega=\varphi=0$, $\kappa$, $X_0,Y_0$ and scale from a plane similarity transformation of $(x,y)$ to $(X,Y)$ (`03-adjustment.md` I.8), $Z_0=\bar Z+c\cdot$scale.
Points with uncertain coordinates: add $J_iR^T\Sigma_{X_i}RJ_i^T$ to the covariance of the image point.

**Constants.** None.

**Accuracy and limits.** In a near-vertical image $X_0$ and $\varphi$, $Y_0$ and $\omega$ are strongly correlated: the pair is much better determined than each alone. Fails on the dangerous cylinder for any number of points on it.

**Numerical care.** Points behind the camera ($u_3\ge0$) during the iteration mean a bad start: reject the step.

**Example (derived).** Points of B.1, plus (1060,1950,115) and (950,1960,130); images (4.174, −0.647), (−2.817, 7.247), (−5.827, −5.149), (−1.229, −5.083), (−6.818, 0.345) mm, equal weights. Start (990,1990,600), 0, 0, 38°. Steps 25.4 m, 4.99 m, 0.0149 m, $4\cdot10^{-5}$ m, $2\cdot10^{-7}$ m.
$\mathbf X_0=(1000.160790,\,2001.036615,\,619.976307)$, $\omega=1.883699115°$, $\varphi=-2.981498324°$, $\kappa=40.005267853°$; $\hat\sigma_0=2.524$ µm, $r=4$; $\sigma_{X_0}=(0.793,\,0.572,\,0.107)$ m; $\sigma_\delta=(279'',\,279'',\,46'')$.
**Second route.** True values (noise of 1 to 3 µm was added): (1000, 2000, 620), 2°, −3°, 40°; the errors +0.16, +1.04, −0.02 m are 0.2, 1.8 and 0.2 times $\sigma$. The residuals are orthogonal to the design matrix (the last step is below $10^{-9}$ m).

**Sources.** Derivation from A.6 and `03-adjustment.md` B.1; the same approach with other angles: [UNC].

## B.3 Intersection (triangulation)

**Purpose.** Object point from two or more oriented images.

**Inputs and outputs.** Poses and image points; $\sigma_x$. Out: $\mathbf X$, $\Sigma_{\mathbf X}$, angle of intersection.

**Symbols.** $\mathbf r_i$ unit ray in the object frame; $t_1,t_2$ distances along the rays (m).

**Formulas.** $\mathbf r_i=R_i(x_i,y_i,-c)^T/|\cdot|$, $\mathbf b=\mathbf X_{02}-\mathbf X_{01}$, $g=\mathbf r_1\cdot\mathbf r_2$. Shortest link of two rays:
$$t_1=\frac{\mathbf b\cdot\mathbf r_1-g\,\mathbf b\cdot\mathbf r_2}{1-g^2},\quad t_2=\frac{g\,\mathbf b\cdot\mathbf r_1-\mathbf b\cdot\mathbf r_2}{1-g^2},\quad\mathbf X^0=\tfrac12(\mathbf X_{01}+t_1\mathbf r_1+\mathbf X_{02}+t_2\mathbf r_2)$$
Any number of rays, linear start: $\Big(\sum(I-\mathbf r_i\mathbf r_i^T)\Big)\mathbf X^0=\sum(I-\mathbf r_i\mathbf r_i^T)\mathbf X_{0i}$.
Then least squares on the image coordinates: rows $J_iR_i^T$, $l_i$ as in B.2, 2 or 3 steps; $r=2n-3$; $\Sigma_{\mathbf X}=\sigma_x^2(\sum R_iJ_i^TJ_iR_i^T)^{-1}$. Angle of intersection $\cos^{-1}|g|$ (or $\operatorname{atan2}(|\mathbf r_1\times\mathbf r_2|,g)$).

**Constants.** None.

**Accuracy and limits.** Fails for parallel rays; below about 2° the depth is of little use. $\Sigma_{\mathbf X}$ leaves out the errors of the poses: B.13.

**Numerical care.** Test $t_1,t_2>0$. $1-g^2$ loses digits for small angles: use $|\mathbf r_1\times\mathbf r_2|^2$.

**Example (derived).** $c=35$; image 1: (1000,2000,620), 2°, −3°, 40°, point (4.174, −0.647); image 2: (1100,2010,625), −1°, 2°, 42°, point (2.125, 2.572) mm. $t=(518.259659,\,516.546060)$ m, start (1079.973127, 2049.984175, 110.393332), gap of the rays 25.76 mm, angle 11.1587°. Least squares: (1079.973116, 2049.984259, 110.392891); $\sigma$ for $\sigma_x=2$ µm: 24.2, 27.8, 212.0 mm.
**Second route.** True point (1080, 2050, 110): error in $Z$ 0.393 m $=1.9\,\sigma$ for the 1 to 3 µm that were added. Normal case A.12: $B\approx100$, $H=510$: $\sigma_Z\approx5.1\cdot14571\cdot\sqrt2\cdot2$ µm $=210$ mm.

**Sources.** Derivation; the least squares form is one block $V$ of B.8.

## B.4 Relative orientation: essential and fundamental matrix

**Purpose.** Relation of two images without any control; the filter for wrong matches.

**Inputs and outputs.** Two poses, or a matrix $E$; out the epipolar condition, or rotation and direction of the base.

**Symbols.** $\mathbf x_i=(x_i,y_i,-c_i)^T$ in the camera frames; $R_{21}=R_2^TR_1$; $\mathbf t=R_2^T(\mathbf X_{01}-\mathbf X_{02})$: $\mathbf u_2=R_{21}\mathbf u_1+\mathbf t$. $\mathbf h_i=(x_i,y_i,1)^T$ in pixels or mm.

**Formulas.** Coplanarity of the base and the two rays:
$$\mathbf x_2^TE\,\mathbf x_1=0,\qquad E=[\mathbf t]_\times R_{21};\qquad\mathbf h_2^TF\,\mathbf h_1=0,\quad F=K_2^{-T}EK_1^{-1}$$
with $\mathbf x_i=K_i^{-1}\mathbf h_i$, here $K_i^{-1}=\begin{bmatrix}1&0&-x_p\\0&1&-y_p\\0&0&-c\end{bmatrix}$. $E$ has 5 degrees of freedom, singular values $(\sigma,\sigma,0)$; $F$ has 7 and only $\det F=0$. Epipolar line of $\mathbf h_1$ in image 2: $\mathbf l_2=F\mathbf h_1$. Epipoles: $F\mathbf e_1=0$, $F^T\mathbf e_2=0$.

Pose from $E=U\operatorname{diag}(1,1,0)V^T$ (make $\det U=\det V=+1$ by changing signs), $W=\begin{bmatrix}0&-1&0\\1&0&0\\0&0&1\end{bmatrix}$: four candidates
$$R_{21}=UWV^T\text{ or }UW^TV^T,\qquad\mathbf t=\pm\mathbf U_3$$
The right one has the points in front of both cameras (B.3, $t_1,t_2>0$). The length of $\mathbf t$ stays unknown.

Error of a match, first order (Sampson), in units of the image coordinates:
$$\varepsilon^2=\frac{(\mathbf h_2^TF\mathbf h_1)^2}{(F\mathbf h_1)_1^2+(F\mathbf h_1)_2^2+(F^T\mathbf h_2)_1^2+(F^T\mathbf h_2)_2^2}$$
Least squares: unknowns $\boldsymbol\delta$ (3) and two of $\mathbf t$ with $|\mathbf t|=1$; or, simpler and better, the bundle of B.7 with two images, image 1 held and the base length held.

**Constants.** None.

**Accuracy and limits.** With all points in one plane $F$ is not determined and $E$ has a second solution; pure rotation ($\mathbf t=0$) gives none. Flat fields from a drone come close to the first case.

**Numerical care.** Scale of $E$, $F$ and their sign are free: compare after normalising.

**Example (derived).** Poses of B.3. $R_{21}$ as angles $-1.119866°,-5.722209°,-2.082180°$; $\mathbf t/|\mathbf t|=(-0.802668163,\,0.590182928,\,-0.086069342)$;
$$E=\begin{bmatrix}0.056254507&0.076612776&0.588803645\\-0.005051677&-0.015881463&0.807097498\\-0.559259711&-0.823378019&0.043235185\end{bmatrix}$$
Singular values 1, 1, 0. **Second route.** $|\mathbf x_2^TE\mathbf x_1|<6\cdot10^{-14}$ for nine points projected by A.6.

**Sources.** [HZ] (in its frame z forward; the relations keep their form); four solutions and the test in front: its section on the essential matrix and figure 8.12. Sampson error: named here from general knowledge, see "Not confirmed".

## B.5 Eight-point and five-point algorithms

**Purpose.** $F$ or $E$ from matches alone: start values and RANSAC.

**Inputs and outputs.** $n\ge8$ matches (eight-point) or 5 (five-point, calibrated cameras). Out: $F$ or $E$.

**Symbols.** $\hat{\mathbf h}$ normalised coordinates.

**Formulas.** *Normalised eight-point algorithm, complete.*
1. In each image shift the centroid to 0 and scale so that the mean distance from it is $\sqrt2$: $\hat{\mathbf h}=T\mathbf h$, $T=\begin{bmatrix}s&0&-s\bar x\\0&s&-s\bar y\\0&0&1\end{bmatrix}$.
2. One row per match for $\mathbf f=(F_{11},F_{12},F_{13},F_{21},\dots,F_{33})$: $(\hat x_2\hat x_1,\hat x_2\hat y_1,\hat x_2,\hat y_2\hat x_1,\hat y_2\hat y_1,\hat y_2,\hat x_1,\hat y_1,1)$.
3. $\mathbf f$ = right singular vector of the smallest singular value.
4. $\hat F=U\operatorname{diag}(s_1,s_2,s_3)V^T\to U\operatorname{diag}(s_1,s_2,0)V^T$.
5. $F=T_2^T\hat FT_1$. For calibrated cameras $E=K_2^TFK_1$, then its first two singular values set to their mean and the third to 0.

*Five-point algorithm, outline.* The five rows of step 2 (in $\mathbf x_i$) leave a four-dimensional null space: $E=aE_1+bE_2+cE_3+E_4$. Put this into
$$\det E=0,\qquad2EE^TE-\operatorname{tr}(EE^T)E=0$$
Ten cubic equations in $a,b,c$. Elimination gives one polynomial of degree 10 in one unknown; each real root gives one $E$, at most ten. Each $E$ then goes through B.4, and a sixth point or the RANSAC count decides. The second condition says that the singular values are $(\sigma,\sigma,0)$: for them $2\sigma^3-2\sigma^2\sigma=0$.

**Constants.** $\sqrt2$.

**Accuracy and limits.** Eight-point: fails for points in a plane; weak for nearly flat ground. Five-point: works for a plane up to a second solution; the usual choice for drones with known $c$. Both only give start values for B.7.

**Numerical care.** Without step 1 the condition of the linear system is worse by a factor of the order of $10^8$ for pixel coordinates; this is the point of [HRT].

**Example (derived).** The three points of B.1, (1060,1950,115), (950,1960,130), (1100,1950,118), (1150,2040,104), (1040,2060,140), (1000,1990,112), images rounded to 0.1 µm. Singular values of the $9\times9$ matrix: 6.6305, 5.5370, …, 0.0330, 0.0000031. Singular values of $E$ before the last step 1.000278, 0.999722. Pose: only one of four candidates has all nine points in front: angles $-1.121799°$, $-5.719429°$, $-2.082622°$, $\mathbf t=(-0.802889283,\,0.590261617,\,-0.083426749)$.
**Second route.** B.4 has the true values: differences below 0.003° and 0.15° in the direction of $\mathbf t$, from a rounding of only 0.1 µm. This shows how weak the linear solution is over flat ground.

**Sources.** Eight-point: [HRT]. Five-point: outline and degree 10 [MAR], which names D. Nistér, IEEE PAMI 26(6), 2004, 756–770 (not readable); trace condition: derivation from the singular values in [HZ].

## B.6 Absolute orientation: 3D similarity transformation

**Purpose.** Puts a free model (block without control, scan) into the object frame.

**Inputs and outputs.** $n\ge3$ common points, weights. Out: scale $1+k$, $R$, $\mathbf t$, covariance.

**Symbols.** As `03-adjustment.md` I.10; $\bar{\mathbf X}_i$ reduced to the weighted centroid.

**Formulas.** The closed forms (singular value decomposition after Umeyama, quaternion after Horn) and the rows for small angles are complete in `03-adjustment.md` I.10 with an example; use them. For large scale factors $\mu=1+k$ is used directly. Added here:

*Covariance*, equal isotropic weights, source points without error, unknowns at the centroid:
$$\Sigma_{\mathbf t_c}=\frac{\sigma_0^2}nI,\qquad\sigma_k=\frac{\sigma_0}{\sqrt{\sum|\bar{\mathbf X}_i|^2}},\qquad\Sigma_{\boldsymbol\omega}=\sigma_0^2\Big(\sum\big(|\bar{\mathbf X}_i|^2I-\bar{\mathbf X}_i\bar{\mathbf X}_i^T\big)\Big)^{-1}$$
These hold for a scale near 1. For a scale $\mu$ divide $\sigma_k$ and $\sigma_{\boldsymbol\omega}$ by $\mu$ ($\sigma_k$ is then the relative error of the scale). Precision of a transformed point at $\bar{\mathbf X}$ from the centroid:
$$\Sigma=\frac{\sigma_0^2}nI+\sigma_k^2\bar{\mathbf X}\bar{\mathbf X}^T+[\bar{\mathbf X}]_\times\Sigma_{\boldsymbol\omega}[\bar{\mathbf X}]_\times^T$$
*Rigid body* (scale fixed to 1): same $R$; $\mathbf t$ with $k=0$.
*Errors in both sets or full covariances*: rows of I.10, weight matrix of one point $(\Sigma_{X'}+\mu^2R\Sigma_XR^T)^{-1}$, iterate.
*Large rotations by least squares*: apply the closed form first, then iterate small $\boldsymbol\omega$: $R\leftarrow R(\boldsymbol\omega)R$.

**Constants.** None.

**Accuracy and limits.** Points near one line: rotation about the line is lost. Points in a plane are sufficient. The error grows with the distance from the centroid, so control belongs at the edge.

**Numerical care.** The $\det$ factor of I.10 is essential for few points or points in a plane.

**Example (derived).** Data of `03-adjustment.md` I.10, $\hat\sigma_0=1.2688$ mm, $n=4$: $\sum|\bar{\mathbf X}|^2=1750400$ m²; $\sigma_{t_c}=0.634$ mm per axis; $\sigma_k=0.959$ ppm; $\sigma_{\omega}=(0.277'',\,0.288'',\,0.199'')$.
**Second route.** $1.2688/\sqrt{1750400}=9.59\cdot10^{-4}$ mm/m.

**Sources.** `03-adjustment.md` [HORN], [EGG]; covariance: derivation.

## B.7 Bundle block adjustment: observations and normal equations

**Purpose.** All images, tie points, control and camera parameters in one least squares solution. The central computation of photogrammetry.

**Inputs and outputs.** Image points $(i,j)$ with $\sigma_x$; control $\mathbf X^{obs}$, GNSS positions, attitude, distances, each with $\sigma$; start values. Out: all poses, points, camera parameters, residuals, covariances.

**Symbols.** $\mathbf s_i$: 6 corrections of image $i$, $(d\mathbf X_{0i},\boldsymbol\delta_i)$; $\mathbf p_j$: 3 corrections of point $j$; $\mathbf q$: camera parameters (B.10). $A^s,A^p,A^q$ rows.

**Formulas.** One image point:
$$\begin{bmatrix}x\\y\end{bmatrix}_{ij}+v=\text{A.6 with A.8 at}(\text{image }i,\text{point }j,\text{camera}),\qquad v=A^s\mathbf s_i+A^p\mathbf p_j+A^q\mathbf q-l$$
With distortion in form 1 of A.8, $a=-u_1/u_3$ and $b_u=-u_2/u_3$ (up; for purely radial terms the sign of $b$ does not matter), $J$ is replaced by
$$J=c\,\frac{\partial(a',b')}{\partial(a,b)}\begin{bmatrix}-1/u_3&0&u_1/u_3^2\\0&-1/u_3&u_2/u_3^2\end{bmatrix},\quad A^s=[-JR^T\ \ J[\mathbf u]_\times],\quad A^p=JR^T$$
Other observations (rows, unknowns not named are 0):

| Observation | Row | $l$ |
|---|---|---|
| control or check coordinate | $I$ at $\mathbf p_j$ | $\mathbf X^{obs}-\mathbf X_j$ |
| antenna position, lever arm $\mathbf a$ in the camera frame (from projection centre to antenna) | $I$ at $d\mathbf X_0$; $-R[\mathbf a]_\times$ at $\boldsymbol\delta$ | $\mathbf X_A^{obs}-\mathbf X_0-R\mathbf a$ |
| the same with shift and drift per strip | add $I$, $I(t-t_0)$ | |
| attitude $R^{obs}$, boresight $B$ | $I$ at $\boldsymbol\delta$ | vector $\boldsymbol\theta$ (A.3) of $R^TR^{obs}B$ |
| distance (scale bar) $j,k$ | $\mp\mathbf e^T$, $\mathbf e=(\mathbf X_k-\mathbf X_j)/s$ | $s^{obs}-s$ |
| camera parameter known before | 1 | |

Normal equations, sums over all observations with $P=\Sigma^{-1}$:
$$\begin{bmatrix}U&W\\W^T&V\end{bmatrix}\begin{bmatrix}\mathbf s\\\mathbf p\end{bmatrix}=\begin{bmatrix}\mathbf e_s\\\mathbf e_p\end{bmatrix},\quad U=\sum A^{sT}PA^s,\ V=\sum A^{pT}PA^p,\ W=\sum A^{sT}PA^p$$
($\mathbf q$ is counted with $\mathbf s$.) $V$ is block diagonal, $3\times3$ per point. $U$ is block diagonal, $6\times6$ per image, plus a full border of the camera parameters. $W$ has a block only where image $i$ sees point $j$. Redundancy: $r=2n_{img.pt}+n_{other}-6n_i-3n_p-n_q$ (+ datum conditions).

Course: start values from B.5, B.1, B.3 image by image; adjust; look for blunders (`03-adjustment.md` F.3, F.9); adjust again; report $\hat\sigma_0$, residuals at control, differences at check points.

**Constants.** None.

**Accuracy and limits.** The model error (unmodelled distortion, moving leaves, rolling shutter) decides, not the arithmetic. Residuals of tie points in the usual programs are given as "reprojection error" in pixels; its RMS is $\hat\sigma_0$ only up to $\sqrt{r/n}$.

**Numerical care.** Keep $\sigma$ of control real: a control point forced with $\sigma=0.1$ mm bends the block. A robust weight for image points in the first rounds.

**Example (derived), the test block.** $5\times3$ vertical images, $H=120\pm1$ m, 24 m along, 37 m across, alternate strips turned by 180°, tilts up to 2°, $c=35$ mm, $k_1=-0.05$, format 36 × 24 mm, $\sigma_x=2.2$ µm (0.5 pixel); 63 points on a $15\times15$ m grid of $120\times90$ m, heights 0 to 6 m; 426 image points. Four corner control points, $\sigma=10,10,15$ mm; unknown: 15 poses, 63 points, $c,x_p,y_p,k_1$. $n=852+12$, $u=90+189+4$, $r=581$; 8 steps from start values wrong by 0.5 m and 0.3°; $\hat\sigma_0=1.019$.
**Second route.** Data simulated with noise of exactly $\sigma_x$, so $\hat\sigma_0=1$ is expected within $1/\sqrt{2\cdot581}=0.029$. The numbers cannot be repeated digit by digit without the random numbers; they test order of size.

**Exact test (derived), repeatable to the digit.** No random numbers.
- Camera: $c=35$ mm, $k_1=-0.05$ (form 1 of A.8), $x_p=y_p=0$, all other coefficients 0; format 36 × 24 mm.
- Images $i=1\dots6$: $\mathbf X_0=(30\,((i-1)\bmod3),\ 40\lfloor(i-1)/3\rfloor,\ 100)$ m, $\omega=\varphi=0$, $\kappa=0$ for $i\le3$ and 180° for $i\ge4$. Image 7: $(30,-80,100)$, $\omega=45°$. Image 8: $(30,120,100)$, $\omega=-45°$; both $\varphi=\kappa=0$.
- Points $p=1\dots25$: $X=15\,((p-1)\bmod5)$, $Y=10\lfloor(p-1)/5\rfloor$, $Z=7p\bmod5$, in m.
- Observations: the exact image coordinates, plus errors in µm $e_x=((3i+2p)\bmod5)-2$, $e_y=((i+3p)\bmod5)-2$. A point is observed where $|x|\le18$, $|y|\le12$ mm (before the errors; the nearest case is 1.1 mm inside). That gives 154 image points. $\sigma_x=\sigma_y=2.2$ µm. Control: points 1, 5, 21, 25 at their true coordinates with $\sigma=10,10,15$ mm.
- Unknown: 8 poses, 25 points, $c$, $k_1$. $n=308+12=320$, $u=125$, $r=195$.

To test the projection: image 1, point 8 at $(30,10,1)$: exact $x=10.551954$, $y=3.517318$ mm, errors $+2$, $-2$ µm.

| Result | Value |
|---|---|
| $v^TPv$; $\hat\sigma_0$ | 72.073591; 0.607954 |
| $c$; $k_1$ | 34.998333 mm; −0.05148807 |
| $\mathbf X_0$ of image 1 | (−0.006676, 0.050999, 99.967279) m |
| $\omega,\varphi,\kappa$ of image 1 | −0.028039°, −0.004795°, −0.002355° |
| $\mathbf X_0$ of image 7 | (29.992377, −79.973307, 100.008816) m |
| Point 1 | (−0.002181, 0.001712, 2.001599) m |
| Point 8 | (29.997212, 9.997887, 1.002050) m |
| Point 13 | (29.998254, 19.996779, 0.999627) m; $\sigma=5.970,\,6.001,\,11.230$ mm (a priori) |

Start $\mathbf X_0$ wrong by (0.5, −0.5, 0.5) m, angles by 0.005 rad, points by (0.3, 0.3, −0.3) m, $c=35.2$, $k_1=0$: the changes fall to $6\cdot10^{-9}$ in five steps.
**Second route.** A second program with partials by central differences, solved by QR from other start values: $v^TPv$, $c$, $k_1$ and the coordinates agree to all digits given.

**Sources.** Structure: [TRI] sections 6.1–6.3 and 9; rows: derivation from A.6. Not checked against the publisher's copy: [TRI].

## B.8 Schur complement and Levenberg-Marquardt

**Purpose.** Solves the normal equations of B.7 with thousands of images and millions of points; keeps the iteration from running away.

**Inputs and outputs.** $U,V,W,\mathbf e_s,\mathbf e_p$. Out: $\mathbf s,\mathbf p$.

**Symbols.** $S$ reduced camera matrix; $\lambda$ damping.

**Formulas.**
$$S=U-WV^{-1}W^T=U-\sum_jW_jV_j^{-1}W_j^T,\quad\bar{\mathbf e}=\mathbf e_s-\sum_jW_jV_j^{-1}\mathbf e_{p,j}$$
$$S\,\mathbf s=\bar{\mathbf e}\ (\text{Cholesky}),\qquad\mathbf p_j=V_j^{-1}(\mathbf e_{p,j}-W_j^T\mathbf s)$$
Block $(i,k)$ of $S$ is not zero only if images $i$ and $k$ share a point. Order the images along the short side of the block, or by a minimum-degree method, to keep the factor sparse.
Inverse blocks: $Q_{ss}=S^{-1}$, $Q_{pp,j}=V_j^{-1}+V_j^{-1}W_j^TS^{-1}W_jV_j^{-1}$, $Q_{sp}=-S^{-1}WV^{-1}$.

*Levenberg-Marquardt.* Replace $U,V$ by $U+\lambda\operatorname{diag}U$, $V+\lambda\operatorname{diag}V$. Start $\lambda=10^{-3}$. Trial step $dx$; predicted decrease of $\Omega=v^TPv$: $\Delta_p=dx^T(\lambda D\,dx+\mathbf e)$ with $D$ the diagonal used and $\mathbf e$ the right side; $\varrho=(\Omega_{old}-\Omega_{new})/\Delta_p$. If $\varrho>0$ accept and set $\lambda\leftarrow\lambda/10$ (at least $10^{-12}$), else reject and set $\lambda\leftarrow10\lambda$. Stop when $\Delta_p<10^{-8}\,\Omega$ or the largest correction is below a hundredth of its $\sigma$. **Last step with $\lambda=0$**; covariances only from the undamped matrix.

**Constants.** The factors 10 and $10^{-3}$ are usual choices, not theory.

**Accuracy and limits.** The Schur form is exact algebra. Damping hides a datum defect: it converges to one of many solutions without a warning. Check the rank (B.9) first.

**Numerical care.** Scale the unknowns (`03-adjustment.md` J.3): metres and radians differ by $10^2$ to $10^3$. A point with nearly parallel rays makes $V_j$ almost singular: remove it or hold its depth.

**Example (derived).** $U=\begin{bmatrix}6&1\\1&5\end{bmatrix}$, $V=\operatorname{diag}(4,2)$, $W=\begin{bmatrix}1&1\\2&1\end{bmatrix}$, $\mathbf e_s=(3,4)$, $\mathbf e_p=(2,1)$. $S=\begin{bmatrix}5.25&0\\0&3.5\end{bmatrix}$, $\bar{\mathbf e}=(2,2.5)$, $\mathbf s=(0.380952381,\,0.714285714)$, $\mathbf p=(0.047619048,\,-0.047619048)$. $Q_{pp,1}=\frac14+\frac1{16}\big(\frac1{5.25}+\frac4{3.5}\big)=0.333333333$.
**Second route.** Back into row 1 of the full system: $6\cdot0.380952+0.714286+0.047619-0.047619=3.000$; row 4: $0.380952+0.714286-2\cdot0.047619=1.000$.

**Sources.** [TRI] section 6.1 (Schur complement), 6.3 (order of elimination), and its glossary for damping; predicted decrease: derivation. Not checked against the publisher's copy: [TRI].

## B.9 Gauge freedom: the datum of a block

**Purpose.** A block without control can be shifted, turned and scaled: seven freedoms. They must be removed on purpose.

**Inputs and outputs.** Block without or with little control; out a regular system and covariances with a known meaning.

**Symbols.** $G$ matrix of the seven free movements, $AG=0$; as in `03-adjustment.md` C.3.

**Formulas.** Rows of $G$ (columns $t_X,t_Y,t_Z,\omega_X,\omega_Y,\omega_Z,k$):

| Unknown | Rows of $G$ |
|---|---|
| $\mathbf p_j$ | $[\,I\ \ -[\mathbf X_j]_\times\ \ \mathbf X_j\,]$ |
| $d\mathbf X_{0i}$ | $[\,I\ \ -[\mathbf X_{0i}]_\times\ \ \mathbf X_{0i}\,]$ |
| $\boldsymbol\delta_i$ | $[\,0\ \ R_i^T\ \ 0\,]$ |

Ways: (a) hold one image and one coordinate of another; (b) inner constraints $G^TS_wdx=0$ with $S_w$ choosing the points (usually all tie points), solved as in `03-adjustment.md` C.3; (c) weighted control, which leaves a regular matrix. Change of datum of a result: S-transformation, `03-adjustment.md` C.4. Least control: 7 independent coordinates, for example two points in 3D and one height, not on one line.
Independent of the datum: image residuals, $\hat\sigma_0$, angles, ratios of distances. Dependent: coordinates and all their $\sigma$.

**Constants.** 7; 6 when a length is known.

**Accuracy and limits.** GNSS positions of at least three images not on one line remove all seven. One straight strip with GNSS leaves the roll about the strip to weak conditions: one more ground point beside the line.

**Numerical care.** Count the eigenvalues of $S$ below $10^{-10}$ of the largest (scaled matrix) before trusting a result.

**Example (derived).** One point $\mathbf X=(10,20,0)$, one image $\mathbf X_0=(0,0,100)$, $R=I$. Turning all by $\omega_X=10^{-3}$: $d\mathbf X=\boldsymbol\omega\times\mathbf X=(0,0,0.020)$, $d\mathbf X_0=(0,-0.100,0)$, $\boldsymbol\delta=(10^{-3},0,0)$. In the camera: $d\mathbf u=R^T(d\mathbf X-d\mathbf X_0)+\mathbf u\times\boldsymbol\delta$, $\mathbf u=(10,20,-100)$: $(0,0.100,0.020)+(0,-0.100,-0.020)=0$.
**Second route.** The zero is the check itself: the image does not notice the movement.

**Sources.** [TRI] section 9; matrix $G$: derivation. Not checked against the publisher's copy: [TRI].

## B.10 Self-calibration and its correlations

**Purpose.** Estimates $c,x_p,y_p$ and distortion in the block itself; the usual way with drones.

**Inputs and outputs.** Block of B.7 with $\mathbf q$ unknown; out $\mathbf q$ with $\Sigma$, correlations.

**Symbols.** $r^2=a^2+b^2$, $g$ of A.8.

**Formulas.** Columns $A^q$ in units of the image coordinates ($a$ right, $b$ here up as $b_u$):

| Parameter | $\partial x$ | $\partial y$ |
|---|---|---|
| $c$ | $a'$ | $b'$ |
| $x_p$; $y_p$ | 1; 0 | 0; 1 |
| $k_i$ | $c\,a\,r^{2i}$ | $c\,b\,r^{2i}$ |
| $p_1$ ($b$ down, $y$ up) | $c\cdot2ab$ | $-c(r^2+2b^2)$ |
| $p_2$ ($b$ down, $y$ up) | $c(r^2+2a^2)$ | $-c\cdot2ab$ |

Correlation $\rho_{12}=q_{12}/\sqrt{q_{11}q_{22}}$ from $S^{-1}$. Why it arises: over flat ground, vertical images, a change $dc$ and $dZ_0=H\,dc/c$ give the same image. A change $dx_p$ and $dX_0=\mp H\,dx_p/c$ do too, but the sign turns with $\kappa$: strips flown in both directions separate them. $k_1$ with $\varphi,\omega$ and heights: the block bends ("doming").
What separates: oblique images (15° to 45°), $\kappa$ differing by 90° or 180°, height differences, GNSS at the camera, control in the interior.

**Constants.** None.

**Accuracy and limits.** Do not keep a parameter whose estimate is below about twice its $\sigma$, or whose correlation with another camera parameter exceeds 0.95. A calibration from a flat block holds for that block only.

**Numerical care.** Give weak parameters an a priori weight from an earlier calibration instead of dropping them.

**Example (derived).** Test block of B.7, four corners as control, prediction $\sqrt{\operatorname{diag}\Sigma}$ as RMS over the other points:

| Variant | $\sigma_c$ | corr. $c,Z_0$ | $\sigma_{X},\sigma_Y$ mm | $\sigma_Z$ mm | largest $\sigma_Z$ |
|---|---|---|---|---|---|
| corners only | 0.221 mm | 0.9985 | 9.9, 8.5 | 69.4 | 98 |
| corners and one in the centre | 0.207 | 0.9991 | 8.5, 7.3 | 29.3 | 43 |
| nine points | 0.173 | 0.9992 | 6.5, 5.8 | 21.4 | 35 |
| corners, camera known | – | – | 9.4, 7.8 | 32.3 | 48 |
| corners and four oblique images (45°) | 0.0095 | 0.81 | 7.3, 7.1 | 13.0 | 16 |

The rays alone (B.3) would give 12 mm (5 mm with the oblique images).
**Second route.** Differences to the true heights of the simulated block: 158, 25, 19, 24, 5 mm RMS. They agree with the prediction in order of size; the 158 mm of the first row is one draw of a strongly correlated error.

**Exact test (derived), repeatable to the digit.** Block and rules of the exact test in B.7, but no observations are needed: $\Sigma=(A^TPA)^{-1}$ with $A$ at the true values. Control in points 1, 5, 21, 25. RMS of $\sigma$ over the other 21 points, in mm:

| Variant | Images, rows, unknowns | $\sigma_X$ | $\sigma_Y$ | $\sigma_Z$ | largest $\sigma_Z$ | $\sigma_c$ mm | $\sigma_{k_1}$ |
|---|---|---|---|---|---|---|---|
| $c,k_1$ unknown | 1–6; 220; 113 | 21.27 | 9.73 | 550.15 | 793.95 (point 12) | 11.0928 | 0.032738 |
| $c,k_1$ known | 1–6; 220; 111 | 8.36 | 7.53 | 28.57 | 34.10 (point 4) | – | – |
| $c,k_1$ unknown, oblique images 7 and 8 | 1–8; 320; 125 | 7.16 | 7.16 | 13.73 | 15.19 (point 24) | 0.029069 | 0.000762 |

The first row is the pure case of doming: all axes exactly parallel, all at one height. $c$ then has $\sigma=11$ mm and the heights half a metre, although the residuals would look perfect. Do not iterate this variant with real observations: the system is nearly singular, and Gauss-Newton wanders. Scale the columns of $A$ to length 1 before inverting.
**Second route.** Partials by central differences and $\Sigma$ from a QR decomposition: the same digits in all three rows.

**Sources.** Derivation and simulation with B.7, B.8. Doming: [JR]. Simulated drone blocks with self-calibration, camera angles within 2° of parallel and no control bend by about 0.2 m over 100 m; oblique images (20° in gentle turns, or fewer at 30°) reduce this by one to two orders of magnitude; $k_1$ and the size of the dome are related linearly. The table here shows the same: 98 mm at worst with control only at the corners, 16 mm with four oblique images.

## B.11 Control points, check points, scale bars in the adjustment

**Purpose.** What enters as an observation and what is kept out.

**Inputs and outputs.** Coordinates with $\sigma$, target measurements; out residuals at control, differences at check points.

**Symbols.** $D_j=\hat{\mathbf X}_j-\mathbf X_j^{obs}$.

**Formulas.** Control: rows of B.7 with $P=\Sigma^{-1}$ from the ground survey (`02-observations.md` H, or the GNSS report), never "fixed". Check point: its image points stay in, its coordinates stay out; $D_j$ is the result.
Expected size of $D_j$: control $\Sigma_{D}=\Sigma_{obs}-\Sigma_{\hat X}$; check $\Sigma_D=\Sigma_{obs}+\Sigma_{\hat X}$. Test $D^T\Sigma_D^{-1}D<\chi^2_{0.95;3}=7.815$.
Leave one out, without a new adjustment, for control point $j$ with adjusted cofactor $\Sigma_{\hat X}$: $D_j^{(-)}=(I-\Sigma_{\hat X}\Sigma_{obs}^{-1})^{-1}D_j$.

**Constants.** $\chi^2_{0.95;3}=7.815$.

**Accuracy and limits.** Residuals at control say how well the block was pressed onto the control. They are no accuracy: they come out too good against independent check points ([SAN], abstract), and the more so the fewer points stand against the free parameters (derivation: the redundancy falls).

**Numerical care.** $\Sigma_{obs}-\Sigma_{\hat X}$ is nearly zero for isolated control with little redundancy: such a point cannot be tested.

**Example (derived).** One height, $\sigma_{obs}=15$ mm, $\sigma_{\hat Z}=12$ mm after adjustment, residual $D=+4$ mm. Expected $\sqrt{225-144}=9.0$ mm. Left out: $D^{(-)}=4/(1-144/225)=11.111$ mm.
**Second route.** Two values of one height: observed $z_1$ ($\sigma=15$) and the rest of the block $z_2$ with $1/\sigma_2^2=1/144-1/225$, $\sigma_2=20$ mm. $\hat z-z_1=(z_2-z_1)\cdot225/(225+400)=0.36(z_2-z_1)$; $4/0.36=11.111$.

**Sources.** `03-adjustment.md` F.2, F.8; [SAN] (abstract); derivation.

## B.12 GNSS-assisted and direct georeferencing

**Purpose.** Positions, or positions and attitude, measured in the air replace most or all ground control.

**Inputs and outputs.** Antenna position at the moment of exposure (m), attitude, lever arm $\mathbf a$, boresight; out $\mathbf X_0$, $R$, or observations for B.7.

**Symbols.** $\mathbf a^b$ from antenna to projection centre in the body frame (A.4); $t_e$ exposure time; $B$ boresight matrix.

**Formulas.** Interpolate the trajectory between epochs $t_1\le t_e\le t_2$: linear for 5 Hz and more in calm flight, otherwise a cubic through four epochs.
$$\mathbf X_0=\mathbf X_A(t_e)+C_n^EC_b^n(t_e)\,\mathbf a^b,\qquad R=C_n^E\,C_b^n(t_e)\,T\,B$$
On a gimbal the lever arm turns with the **drone** up to the gimbal and with the **camera** after it.
Direct georeferencing: ground point by A.6 inverse or B.3 with these poses. Error budget at height $H$, ray angle $\tau$ from the vertical:
$$\sigma_{\text{plan}}^2\approx\sigma_{XY}^2+\Big(\frac{H\sigma_{\omega\varphi}}{\cos^2\tau}\Big)^2+(H\tan\tau\,\sigma_\kappa)^2+(v\,\sigma_t)^2+\Big(\frac Hc\sigma_x\Big)^2$$
Assisted: put $\mathbf X_A$ into B.7 as observation with its $\Sigma$; unknown shift per flight (and drift) if the GNSS solution is not fixed or its datum differs. Boresight $\boldsymbol\beta$ and lever arm can be unknown in a calibration flight: rows $\partial\boldsymbol\theta/\partial\boldsymbol\beta=-I$ and $R\,\delta\mathbf a$. The lever arm along the view axis is inseparable from $c$ over flat ground.

**Constants.** None.

**Accuracy and limits.** RTK or PPK positions: 1 to 3 cm (`05-gnss.md`). Drone attitude 0.02° to 0.5°: too weak for direct georeferencing at survey accuracy, sufficient as start value. [ASPRS] names direct georeferencing as possible without ground control but asks for check points in any case, and for a cross strip at both ends of the block when loss of lock may leave shifts per strip.

**Numerical care.** Time: GPS time and UTC differ by 18 s; the time stamp of an image file is not the exposure time. $v\,\sigma_t$: 1 ms at 8 m/s is 8 mm.

**Example (derived).** $\mathbf X_A=(500,700,150)$, attitude of A.4, $\mathbf a^b=(0.12,-0.03,0.45)$ m: $\mathbf X_0=(500.130413,\,700.091780,\,149.561401)$. Attitude error 0.05° at $H=120$ m: 0.105 m at the nadir, 0.140 m at $\tau=30°$.
**Second route.** Distance $|\mathbf X_0-\mathbf X_A|=0.466690=|\mathbf a^b|$.
In the test block of B.7, camera positions with $\sigma=(20,20,30)$ mm: without any control $\sigma_Z=227$ mm (nearly one common shift of all heights, from $c$), with one control point in the centre 32 mm in height and 59, 47 mm in plan.

**Sources.** Transformation chain: [BH] section 4, [PXR]; control pattern: [ASPRS] addendum III, F.4; error budget: derivation. Not checked against the publisher's copy: [BH], [ASPRS].

## B.13 Covariance of the tie points

**Purpose.** Precision of each object point, with the errors of poses and camera in it.

**Inputs and outputs.** $S^{-1},V_j,W_j$ of B.8; out $\Sigma_{\mathbf X_j}$, relative precision of two points.

**Symbols.** $K_j=V_j^{-1}W_j^T$.

**Formulas.**
$$\Sigma_{\mathbf X_j}=\hat\sigma_0^2\big(V_j^{-1}+K_jS^{-1}K_j^T\big),\qquad\Sigma_{\mathbf X_j\mathbf X_k}=\hat\sigma_0^2K_jS^{-1}K_k^T$$
$$\Sigma_{\mathbf X_k-\mathbf X_j}=\Sigma_{jj}+\Sigma_{kk}-\Sigma_{jk}-\Sigma_{jk}^T$$
Only the blocks of $S^{-1}$ of images that see $j$ are needed: sparse inverse, `03-adjustment.md` J.4. A new point measured afterwards with rows $A^s,A^p$ in the same images has the same formula.
Error ellipse and ellipsoid: `03-adjustment.md` G.1, G.3.

**Constants.** None.

**Accuracy and limits.** The first term is what most quick estimates give. The second decides in large blocks with little control. Both assume that the tie points are independent; thousands of points in one image share the same unmodelled distortion, so $\Sigma$ is too small in practice. Check points tell by how much.

**Numerical care.** Use $\hat\sigma_0$ only when $r$ is large and the test F.1 of `03-adjustment.md` does not point to a wrong model.

**Example (derived).** The small system of B.8: $\Sigma_{p_1}=\frac14+\frac1{12}=0.333333$: a quarter of the variance comes from the poses. Test block: rays only 12 mm, complete 69, 29, 21 mm (table in B.10).
**Second route.** $K_1=\frac14(1,2)$; $K_1S^{-1}K_1^T=\frac1{16}\big(\frac1{5.25}+\frac4{3.5}\big)=0.083333$.

**Sources.** Derivation from B.8; block inverse also in [TRI] section 6.1. Not checked against the publisher's copy: [TRI].

## B.14 How many control points, and where

**Purpose.** Plan of the ground control.

**Inputs and outputs.** Area, wanted accuracy, GNSS on board or not; out number, places, required accuracy.

**Symbols.** None new.

**Formulas.** No closed formula is confirmed by the standard or the studies read. The procedure:
1. Required accuracy of the ground control by [ASPRS] 7.10: for planimetric products $\mathrm{RMSE}_H\le\frac12\mathrm{RMSE}_{H,\text{product}}$ and $\mathrm{RMSE}_V\le\mathrm{RMSE}_{H,\text{product}}$; with elevation data both $\le\frac12$ of the product's value. The same limits hold for the aerial triangulation (7.9).
2. Simulate the block (`03-adjustment.md` L.2 with B.7, B.8) and place control until $\sigma$ at the worst place is at most half the wanted RMSE.
3. Pattern without GNSS on board: control around the whole edge and heights in the interior. With GNSS: control at the corners, in the interior for check; for a strip, points on both sides every 6 to 8 models ([ASPRS] addendum III, F.4). Two cross strips when the GNSS solution may jump between strips.
4. Never fewer than 5 for a small block with self-calibration: four at the corners, one inside; one more to survive a loss. Check points are extra.

**Constants.** Factor $\frac12$ in Edition 2 (2024).

**Accuracy and limits.** [SAN]: 1200 ha, more than 100 points, more than 2500 images, 3465 combinations: accuracy improves with the number of points and with even distribution, control residuals overstate it, and the GSD limits what can be reached. Its numerical thresholds were not readable (abstract only). [VIL] (abstract), a quarry: even distribution is best; points only at the edge about double the error (2.53 and 3.11 m against 1.58 m), points only in the centre make it four times as large (6.23 m); with even distribution the RMSE falls from 4.11 m with 4 points to 0.86 m with 10. These errors are far above any survey accuracy, so take from it the order of the patterns, not the numbers. [KER] p. 172: with RTK positions but no control the heights at the check points are off; at least one control point is needed. Rule 4 is a derivation from the table in B.10.

**Numerical care.** None.

**Example (published) [ASPRS] tables B.1, B.2.** Product 50 cm $\mathrm{RMSE}_H$. Planimetric only: triangulation and control 25 cm in plan, 50 cm in height. With elevation data (the same 50 cm): 25 and 25 cm.
**Example (derived).** Table in B.10: a fifth point in the centre lowers $\sigma_Z$ from 69 to 29 mm.
**Second route.** The errors of the simulated heights fall from 158 to 25 mm.

**Sources.** [ASPRS] sections 7.9, 7.10, tables B.1, B.2, addendum III; [SAN] and [VIL] (abstracts); [KER]. Not checked against the publisher's copy: [ASPRS].

## B.15 Accuracy assessment with check points

**Purpose.** The statement on accuracy in the report of a survey.

**Inputs and outputs.** Differences product minus check, $n$ points; accuracy of the check survey. Out: mean, RMSE, NSSDA and ASPRS values.

**Symbols.** $d_i$ difference; $\bar d$, $s$ mean and standard deviation; index 1 comparison, 2 check survey.

**Formulas.**
$$\bar d=\frac1n\sum d_i,\quad s=\sqrt{\frac{\sum(d_i-\bar d)^2}{n-1}},\quad\mathrm{RMSE}=\sqrt{\frac1n\sum d_i^2},\quad\mathrm{RMSE}^2=\bar d^2+\frac{n-1}ns^2$$
[ASPRS] Edition 2, Version 2: $\mathrm{RMSE}_H^2=\mathrm{RMSE}_X^2+\mathrm{RMSE}_Y^2$; product value $\sqrt{\mathrm{RMSE}_1^2+\mathrm{RMSE}_2^2}$; $\mathrm{RMSE}_{3D}^2=\mathrm{RMSE}_H^2+\mathrm{RMSE}_V^2$ (`03-adjustment.md` G.8). Reported as RMSE, not at 95 %.
NSSDA (1998): 95 % values $1.7308\,\mathrm{RMSE}_r$ and $1.9600\,\mathrm{RMSE}_z$, 20 points (`03-adjustment.md` G.5).
Number of check points, [ASPRS] table C.1: 30 up to 1000 km²; 10 more for each further 1000 km² begun, $n=30+10\lceil A/1000-1\rceil$; at most 120. Fewer than 30: allowed, with the special wording of its section 7.16.
Uncertainty of an RMSE without bias: $n\,\mathrm{RMSE}^2/\sigma^2\sim\chi^2_n$, so 95 % limits for $\sigma$ are $\mathrm{RMSE}\sqrt{n/\chi^2_{0.975;n}}$ and $\mathrm{RMSE}\sqrt{n/\chi^2_{0.025;n}}$. Bias test: $|\bar d|>t_{0.975;n-1}\,s/\sqrt n$.
Blunder in [ASPRS] addendum III: a difference above three times the required RMSE; to be explained, not silently dropped.

**Constants.** $\chi^2_{0.025;30}=16.791$, $\chi^2_{0.975;30}=46.979$, $t_{0.975;29}=2.045$; 1.7308; 1.9600.

**Accuracy and limits.** The check survey must be at least twice as good as the product. Check points on open hard ground say nothing about vegetation. Points must not be control.

**Numerical care.** Report $n$, $\bar d$ and the largest $|d|$ with the RMSE.

**Example (published, recomputed) [ASPRS] C.7.** Check points by RTK with $\mathrm{RMSE}_{V2}=3$ cm, fit $\mathrm{RMSE}_{V1}=1$ cm: $\sqrt{1+9}=3.16$ cm.
**Example (derived).** $n=30$, RMSE 30 mm: 95 % limits of $\sigma$: $30\sqrt{30/46.979}=23.97$ mm and $30\sqrt{30/16.791}=40.10$ mm. Area 2500 km²: 50 points, as in the table.
**Second route.** Wilson and Hilferty: $\chi^2_p\approx n\big(1-\frac2{9n}+z_p\sqrt{\frac2{9n}}\big)^3$ gives 46.98 and 16.78 for $n=30$.

**Sources.** [ASPRS] 7.12, 7.16, C.3, C.7, addendum III; confidence limits: `03-adjustment.md` A.3, F.1. Not checked against the publisher's copy: [ASPRS].

---

# C. Dense products

## C.1 Dense matching: semi-global matching, in outline

**Purpose.** A depth for nearly every pixel of an oriented image pair; the source of point clouds and surface models from images.

**Inputs and outputs.** Two rectified images (C.2), range of disparities $0\dots D-1$ (pixels), penalties. Out: disparity $d(\mathbf p)$ with fraction, or "no value".

**Symbols.** $C(\mathbf p,d)$ matching cost; $L_{\mathbf r}$ cost along path direction $\mathbf r$; $P_1<P_2$ penalties; $[\cdot]$ 1 if true, else 0.

**Formulas.** *Cost by census.* For each pixel a bit string over a window (for example 9 × 7): bit 1 where the neighbour is darker than the centre. $C(\mathbf p,d)$ is the number of different bits (Hamming distance) between pixel $\mathbf p$ of image 1 and pixel $\mathbf p-(d,0)$ of image 2.
*Energy to be made small*:
$$E(D)=\sum_{\mathbf p}\Big(C(\mathbf p,D_p)+\sum_{q\in N_p}P_1[|D_p-D_q|=1]+\sum_{q\in N_p}P_2[|D_p-D_q|>1]\Big)$$
*Paths*, from the image edge inwards, for 8 (or 16) directions $\mathbf r$, $L=C$ at the edge:
$$L_{\mathbf r}(\mathbf p,d)=C(\mathbf p,d)+\min\Big(L_{\mathbf r}(\mathbf p{-}\mathbf r,d),\ L_{\mathbf r}(\mathbf p{-}\mathbf r,d\pm1)+P_1,\ \min_iL_{\mathbf r}(\mathbf p{-}\mathbf r,i)+P_2\Big)-\min_kL_{\mathbf r}(\mathbf p{-}\mathbf r,k)$$
$S(\mathbf p,d)=\sum_{\mathbf r}L_{\mathbf r}(\mathbf p,d)$; $d^*=\arg\min_dS$. Fraction by a parabola:
$$d=d^*+\frac{S(d^*-1)-S(d^*+1)}{2\big(S(d^*-1)-2S(d^*)+S(d^*+1)\big)}$$
*Consistency*: match again with image 2 as reference; keep $\mathbf p$ only when both disparities agree within 1.

**Constants.** $P_1,P_2$ depend on the cost and are tuned; $P_2$ is often lowered at strong image edges.

**Accuracy and limits.** Working value 0.2 to 1 pixel on textured surfaces (from no source read, see "Not confirmed"). Fails on water, glass, uniform paint; edges of roofs and kerbs are rounded; vegetation is random. Census keeps working under local changes of brightness.

**Numerical care.** The last term keeps $L$ below $C_{\max}+P_2$, so 16-bit integers are enough. The parabola pulls fractions towards whole pixels.

**Example (derived).** One row, 3 pixels, 4 disparities, $C=(5,2,6,9),(4,6,1,7),(8,3,5,2)$, $P_1=1$, $P_2=4$, paths from the left and from the right.
Left: (5,2,6,9), (5,6,2,11), (11,4,5,3). Right: (9,3,6,10), (6,7,2,7), (8,3,5,2). Sum: (14,5,12,19), (11,13,4,18), (19,7,10,5). Disparities 1, 2, 3; with fraction 1.0625, 1.8913, 3 (at the edge, no fraction).
**Second route.** By hand, left path, pixel 2, $d=0$: $4+\min(5,\,2+1,\,2+4)-2=5$.

**Sources.** Energy, census, paths, consistency test: [SGM] equation 2 and pp. 175–176. Recursion, bound $L\le C_{\max}+P_2$, sum over the paths (at least 8, better 16), parabola and consistency test with limit 1: [HH8] equations 11 to 15. Compared term by term: the recursion here is its equation 13. Two details there: $P_2=P_2'/|I(\mathbf p)-I(\mathbf p-\mathbf r)|$, never below $P_1$; and the matching cost is mutual information, not census.

## C.2 Epipolar rectification, disparity to depth

**Purpose.** Turns both images so that matches lie in the same row.

**Inputs and outputs.** Two poses, $c$; out a common rotation $R_n$, homographies, and 3D points from disparity.

**Symbols.** $\mathbf b=\mathbf X_{02}-\mathbf X_{01}$, $B=|\mathbf b|$; index $n$: rectified image; $c_n$ its principal distance.

**Formulas.** Columns of $R_n$: $\mathbf n_1=\mathbf b/B$; $\mathbf n_2=\mathbf z_m\times\mathbf n_1/|\cdot|$ with $\mathbf z_m$ the mean of the third columns of $R_1,R_2$; $\mathbf n_3=\mathbf n_1\times\mathbf n_2$.
Rectified direction to original image $i$: $\mathbf w=R_i^TR_n(x_n,y_n,-c_n)^T$, $x=-c\,w_1/w_3$, $y=-c\,w_2/w_3$, then distortion (A.8), pixel (A.7), interpolation (C.3).
Disparity $d=x_{n1}-x_{n2}>0$; in the rectified frame of image 1
$$X_n=\frac{B\,x_{n1}}d,\quad Y_n=\frac{B\,y_n}d,\quad Z_n=-\frac{c_nB}d,\qquad\mathbf X=\mathbf X_{01}+R_n(X_n,Y_n,Z_n)^T$$

**Constants.** None.

**Accuracy and limits.** Fails when the base points into the image (epipole inside the picture). An orientation error shows as row difference: the RMS of $y_{n1}-y_{n2}$ of tie points must be below about half a pixel.

**Numerical care.** Interpolate each image once only: put rectification and distortion into one mapping.

**Example (derived).** $B=49.14$ m, $c_n=7954.5455$ pixels, $x_{n1}=1000$, $y_n=500$, $d=3276$: $(X_n,Y_n,Z_n)=(15.000,\,7.500,\,-119.318182)$ m.
**Second route.** $1000\cdot119.318182/7954.5455=15.000$.

**Sources.** Derivation from A.6; normal case A.12.

## C.3 Orthorectification

**Purpose.** An image with map geometry.

**Inputs and outputs.** Image, pose, interior orientation, height model $Z(X,Y)$, cell size. Out: raster in the grid of the object frame.

**Symbols.** $f_c,f_r$ fractions of column and row; $g_{ij}$ pixel values.

**Formulas.** For each cell centre $(X,Y)$: height $Z$ from the model; A.6 with distortion to $(x,y)$; A.7 to $(C,W)$; value there. Bilinear, in the corner convention: $C'=C-\frac12$, $W'=W-\frac12$, $i=\lfloor W'\rfloor$, $j=\lfloor C'\rfloor$, $f_c=C'-j$, $f_r=W'-i$,
$$g=(1-f_r)\big((1-f_c)g_{i,j}+f_cg_{i,j+1}\big)+f_r\big((1-f_c)g_{i+1,j}+f_cg_{i+1,j+1}\big)$$
*True orthophoto*: with a surface model, a cell is visible only if no surface point on the ray from $\mathbf X_0$ to the cell is higher than the ray. Test by steps along the ray, or keep for each image pixel the smallest distance and refuse cells farther away by more than a tolerance.
*Mosaic*: for each cell the image with the smallest ray angle $\tau$, seams along lines of low contrast, not across buildings.
Error of position:
$$\sigma_{XY}^2=\Big(\frac Hc\sigma_x\Big)^2+(\tan\tau\,\sigma_Z)^2+\sigma_{\text{orientation}}^2$$

**Constants.** None.

**Accuracy and limits.** The height model decides far from the nadir. With a terrain model, roofs and bridges lean (A.13).

**Numerical care.** Cell not smaller than the GSD. The world file names the **centre** of the first cell, GeoTIFF usually its corner: half a cell (`docs/research/formats/04-point-clouds-and-imagery.md`).

**Example (derived).** Cell (1080,2050), $Z=110$, pose of A.6: pixel $C=5046.389793$, $W=2881.351357$ (A.7); $j=5045$, $i=2880$, $f_c=0.889793$, $f_r=0.851357$; values 100, 110 / 120, 140: $g=133.5004$. Height wrong by 0.5 m: $\tan\tau=\sqrt{80^2+50^2}/510=0.184981$, shift 0.0925 m.
**Second route.** The ray from $\mathbf X_0$ to $(1080,2050,110.5)$ cut with $Z=110$ gives a point 0.09258 m away from $(1080,2050)$. The small difference to 0.0925 is of second order: the denominator is 509.5 m instead of 510 m.

**Sources.** Derivation from A.6; [ASPRS] section 7.3 for the accuracy classes of orthophotos. Not checked against the publisher's copy: [ASPRS].

## C.4 Digital surface model and terrain model

**Purpose.** Names and makes the two height products from a cloud.

**Inputs and outputs.** Points; cell $\Delta$; out raster of heights, or a triangulated surface (E).

**Symbols.** DSM: top of everything. DTM (bare earth): ground without buildings and plants.

**Formulas.** *DSM*: per cell the highest, or a high percentile (for example 95 %), of the last cleaned points; empty cells by interpolation (E). *DTM*: classify ground (D), then triangulate the ground points (E). Normalised heights: $\mathrm{nDSM}=\mathrm{DSM}-\mathrm{DTM}$.
Points per cell $n=\rho\Delta^2$ at density $\rho$; share of empty cells for points placed at random $e^{-n}$. For less than 5 % empty cells $n\ge3$: $\Delta\ge\sqrt{3/\rho}$.
Mean of a cell: $\sigma^2\approx\sigma_z^2/n+\frac{\Delta^2}{12}(\tan^2\alpha_X+\tan^2\alpha_Y)/n+\sigma_{\text{common}}^2$, slopes $\alpha$; $\Delta^2/12$ is the variance of a uniform position in the cell.

**Constants.** $\frac1{12}$.

**Accuracy and limits.** Images see the ground only where at least two rays reach it: under plants no DTM from photogrammetry. The highest value of $n$ noisy points is too high by about $\sigma_z\cdot1.16$ for $n=5$: for hard ground use the median or mean.

**Numerical care.** State the cell reference (centre or corner) and the value for "no data".

**Example (derived).** $\rho=25$ points/m²: $\Delta=0.5$ m, $n=6.25$, empty $0.19\,\%$. $\sigma_z=20$ mm, slope 10 % in $X$: $\sqrt{(400+20833\cdot0.01)/6.25}=9.87$ mm.
**Second route.** $\Delta^2/12=0.0208333$ m² $=20833$ mm²; $608.33/6.25=97.33$; root 9.87.

**Sources.** Derivation. Expected maximum of 5 normal values, 1.163: checked by simulation with $10^7$ random numbers.

## C.5 Error propagation from image measurement to a 3D point

**Purpose.** Covariance for each point of a dense cloud, as needed by surfaces and volumes.

**Inputs and outputs.** $\sigma_{x},\sigma_y$ of the reference pixel, $\sigma_d$ of the disparity, geometry of C.2, pose covariance. Out: $\Sigma_{\mathbf X}$.

**Symbols.** 0.1, C.2.

**Formulas.**
$$J_n=\frac{\partial(X_n,Y_n,Z_n)}{\partial(x,y,d)}=\frac Bd\begin{bmatrix}1&0&-x/d\\0&1&-y/d\\0&0&c_n/d\end{bmatrix},\qquad\Sigma_n=J_n\operatorname{diag}(\sigma_x^2,\sigma_y^2,\sigma_d^2)J_n^T$$
$$\Sigma_{\mathbf X}=R_n\Sigma_nR_n^T+\Sigma_{\text{pose}},\qquad\Sigma_{\text{pose}}=K_jS^{-1}K_j^T\hat\sigma_0^2\ \text{(B.13), taken from the nearest tie points}$$
$\sigma_{Z_n}=Z_n^2\sigma_d/(c_nB)$, the normal case of A.12. Several pairs: $\Sigma_n^{-1}$ add up as far as the pairs are independent; pairs that share an image are not. Rigorous: B.3 with all rays.
Splitting for later use: **random** part $\Sigma_n$ (averages out) and **common** part $\Sigma_{\text{pose}}$ (does not, equal for neighbouring points).

**Constants.** None.

**Accuracy and limits.** The depth error grows with the square of the distance. Smoothing in the matching correlates neighbours over several pixels: averaging $n$ points gives less than $1/\sqrt n$.

**Numerical care.** Work in the rectified frame, turn at the end.

**Example (derived).** C.2 with $\sigma_x=\sigma_y=0.1$, $\sigma_d=0.3$ pixel: $\sigma_{X_n}=2.034$, $\sigma_{Y_n}=1.650$, $\sigma_{Z_n}=10.927$ mm; correlation of $X_n$ and $Z_n$ $-0.675$.
**Second route.** $119.318^2\cdot0.3/(7954.5\cdot49.14)=10.93$ mm.

**Sources.** Derivation (`03-adjustment.md` A.4).

---

# D. Lidar

## D.1 Georeferencing equation of a moving scanner

**Purpose.** Ground coordinates of a laser point from drone, aircraft or vehicle.

**Inputs and outputs.** Trajectory (antenna or IMU position $\mathbf X_G$, attitude $\psi,\vartheta,\phi_r$) at the time of the pulse, range $\rho$ (m), scan angle $\theta$, lever arm, boresight. Out: $\mathbf X$ in the object frame.

**Symbols.** Body frame b of A.4 (forward, right, down). Scanner frame s nominally parallel to b. $B=R_b^s$ boresight matrix; $\boldsymbol\beta=(\beta_x,\beta_y,\beta_z)$ its small angles; $\mathbf l^b$ lever arm from the trajectory point to the scanner origin.

**Formulas.** Rotations from right to left, each named:
1. scan mirror: $\mathbf r^s=\rho\,(0,\ \sin\theta,\ \cos\theta)^T$ ($\theta$ positive to the right, 0 = straight down; for a scanner with two angles use its own polar formula);
2. boresight, scanner to body: $B=R_z(\beta_z)R_y(\beta_y)R_x(\beta_x)$;
3. attitude, body to local level north-east-down: $C_b^n=R_z(\psi)R_y(\vartheta)R_x(\phi_r)$;
4. local level to object frame: $T$ (NED to ENU), with the convergence of A.4 when the object frame is a map grid.
$$\mathbf X=\mathbf X_G(t)+C_n^E\,C_b^n(t)\big(\mathbf l^b+B\,\mathbf r^s\big),\qquad C_n^E=T\text{ in a local frame}$$
Partials, with $C=C_n^EC_b^n$, $\mathbf q=\mathbf l^b+B\mathbf r^s$:

| By | Column(s) |
|---|---|
| $\mathbf X_G$ | $I$ |
| $\phi_r$ | $C\,(\mathbf e_x\times\mathbf q)$ |
| $\vartheta$ | $C_n^ER_z(\psi)R_y(\vartheta)\,(\mathbf e_y\times R_x(\phi_r)\mathbf q)$ |
| $\psi$ | $C_n^E\,(\mathbf e_z\times C_b^n\mathbf q)$ |
| small boresight turn $d\boldsymbol\beta$, $B\leftarrow R(d\boldsymbol\beta)B$ | $-C\,[B\mathbf r^s]_\times$ |
| $\mathbf l^b$ | $C$ |
| $\rho$ | $CB\mathbf r^s/\rho$ |
| $\theta$ | $CB\,\rho(0,\cos\theta,-\sin\theta)^T$ |

Inverse (for simulation): $\mathbf r^s=B^T\big(C^T(\mathbf X-\mathbf X_G)-\mathbf l^b\big)$, $\rho=|\mathbf r^s|$, $\theta=\operatorname{atan2}(r_y,r_z)$; $r_x$ must be 0.

**Constants.** None.

**Accuracy and limits.** The formula is exact. Makers differ in the sign of $\theta$, the direction of the lever arm (IMU to scanner or back) and the order in $B$: test with one flat field flown in two directions. Large mounting angles (scanner turned by 90°) go into a fixed matrix in front of $B$.

**Numerical care.** Interpolate the attitude by quaternions (A.3), the position linearly, both to the time of the pulse. For map grids apply the scale factor (`04-cogo.md`) or compute in a local frame and convert the points.

**Example (derived).** $\mathbf X_G=(500,700,150)$; roll 1.5°, pitch −2°, yaw 60°; $\boldsymbol\beta=(0.05°,-0.03°,0.1°)$; $\mathbf l^b=(0.10,0.02,0.25)$ m; $\rho=130$ m, $\theta=25°$: $\mathbf X=(522.211433,\,653.071973,\,30.561391)$.
**Second route.** $\partial\mathbf X/\partial\phi_r=(-61.320690,\,102.598691,\,-51.715058)$ m/rad by the table and by central differences.

**Sources.** [GLE] equation 1.1 (same structure; there the lever arm is described as running from the scanner to the navigation centre, but it is added; test the sign on real data); partials: derivation. Not checked against the publisher's copy: [GLE].

## D.2 Error budget of lidar points

**Purpose.** Predicts the accuracy before flight; tells which term decides.

**Inputs and outputs.** Standard deviations of all terms, height $H$; out $\sigma_X,\sigma_Y,\sigma_Z$, share of each.

**Symbols.** 0.1, D.1.

**Formulas.** Rigorous: $\Sigma_{\mathbf X}=\sum_kG_k\Sigma_kG_k^T$ with the columns $G_k$ of D.1.
Short form, level flight, along ($a$) and across ($c$) the line, $D=H\tan\theta$:

| Term | $\sigma_a$ | $\sigma_c$ | $\sigma_Z$ |
|---|---|---|---|
| roll, boresight $x$, scan angle | 0 | $H\sigma$ | $D\sigma$ |
| pitch, boresight $y$ | $H\sigma$ | 0 | 0 |
| yaw, boresight $z$ | $D\sigma$ | 0 | 0 |
| range | 0 | $\sin\theta\,\sigma_\rho$ | $\cos\theta\,\sigma_\rho$ |
| GNSS, lever arm | $\sigma$ | $\sigma$ | $\sigma$ |

On a slope the plan error becomes height error: $\sigma_{Z,\text{surface}}^2=\sigma_Z^2+\tan^2\alpha\,\sigma_{\text{plan}}^2$. Beam: footprint $\rho\gamma_b$ for divergence $\gamma_b$; the angular uncertainty inside it is taken as $\gamma_b/4$ in [GLE].
Horizontal estimate of [ASPRS] 7.6, IMU errors as angles, $H$ flying height:
$$\mathrm{RMSE}_H=\sqrt{\sigma_{GNSS}^2+\left(\frac{\tan\sigma_{\text{roll/pitch}}+\tan\sigma_{\text{yaw}}}{1.478}\,H\right)^2}$$

**Constants.** 1.478 of [ASPRS] (explained there as part of one author's method).

**Accuracy and limits.** GNSS, boresight and lever arm errors are common to a whole flight line: they do not average out over many points. Typical values in [GLE]: IMU of a good system 0.005° roll and pitch, 0.008° yaw; boresight by least squares 0.001° and 0.004°, by hand 0.005° and 0.008°; range 2 cm; lever arm 2 cm.

**Numerical care.** Angles in rad.

**Example (published) [ASPRS] table B.8.** GNSS 10 cm, roll/pitch 10″, yaw 15″. $H=1000$ m: 12.9 cm; 2000 m: 19.2; 4000 m: 34.3 cm. The formula gives the same. The other values of the table: 500 m 10.7; 1500 m 15.8; 2500 m 22.8; 3000 m 26.5; 3500 m 30.4; 4500 m 38.2; 5000 m 42.0 cm. They need the unrounded GNSS error: the text above the table says 0.10 m \"based on 0.07 m in either X or Y\", that is $0.07\sqrt2=0.09899$ m. With it the formula gives nine of the ten values exactly; with 0.10 m it gives 10.8, 15.9 and 26.6 at 500, 1500 and 3000 m. Only at 5000 m does the formula give 42.2 against the printed 42.0: an error of the table, since no pair of constants meets all ten values.
**Example (derived).** Point of D.1, $H=119.44$ m. In mm:

| Term | $\sigma$ | X | Y | Z |
|---|---|---|---|---|
| GNSS | 20, 20, 30 mm | 20.0 | 20.0 | 30.0 |
| roll; pitch | 0.015° | 16.1; 27.1 | 26.9; 15.6 | 13.5; 1.1 |
| yaw | 0.05° | 41.0 | 19.4 | 0 |
| boresight $x,y$; $z$ | 0.01°; 0.02° | 20.8; 16.6 | 20.6; 9.5 | 9.1; 0.7 |
| lever arm | 10 mm | 10.0 | 10.0 | 10.0 |
| range | 20 mm | 3.4 | 7.2 | 18.3 |
| scan angle | 0.01° | 10.7 | 17.9 | 9.0 |
| **all** | | **63.2** | **52.2** | **41.0** |

**Second route.** Short form for roll: $119.44\cdot0.015°=31.3$ mm across; table: $\sqrt{16.1^2+26.9^2}=31.3$ mm.

**Sources.** [GLE] sections 2–3, tables 1–3; [ASPRS] 7.6 (p. 21), B.8 (pp. 49–50), formula and table read from the page image; derivation. Not checked against the publisher's copy: [ASPRS], [GLE].

## D.3 Boresight calibration and strip adjustment

**Purpose.** Finds $\boldsymbol\beta$ (and further system errors) from overlapping flight lines.

**Inputs and outputs.** Raw data of D.1 for points on planar surfaces seen in several lines; out $\boldsymbol\beta$ with covariance, plane parameters, residuals.

**Symbols.** Plane $j$: unit normal $\mathbf n_j$, distance $d_j$: $\mathbf n_j\cdot\mathbf X=d_j$.

**Formulas.** Condition for each laser point $i$ on plane $j$: $\mathbf n_j\cdot\mathbf X_i(\boldsymbol\beta)-d_j=0$. Linearised, one row:
$$v=-\mathbf n_j^TC\,[B\mathbf r^s]_\times\,d\boldsymbol\beta+\mathbf X_i^Td\mathbf n_j-dd_j-\big(d_j-\mathbf n_j\cdot\mathbf X_i\big)$$
plus the constraint row $\mathbf n_j^Td\mathbf n_j=\frac12(1-\mathbf n_j\cdot\mathbf n_j)$ per plane. Weight $1/(\mathbf n^T\Sigma_{\mathbf X}\mathbf n)$ from D.2 without the common terms. Eliminate the planes by the Schur complement (B.8). Update $B\leftarrow R(d\boldsymbol\beta)B$. Further unknowns, same way: range offset (column $\mathbf n^TCB\mathbf r^s/\rho$), lever arm, shift per flight line (column $\mathbf n^T$).
*Strip adjustment without raw data*: per strip $s$ a correction $\mathbf X'=\mathbf X+\mathbf t_s+\boldsymbol\omega_s\times(\mathbf X-\bar{\mathbf X}_s)$, perhaps with a drift in time; condition point of one strip on the local plane of the other (D.6), all pairs together, control planes hold the datum (D.7).
By eye, flat ground, two opposite lines: a roll error $\beta_x$ shows as height difference $2D\beta_x$ at distance $D$ from the line; a pitch error moves objects along the line by $2H\beta_y$; a yaw error is seen in parallel lines at the side as $S\beta_z$ along the line, $S$ distance of the lines.

**Constants.** None.

**Accuracy and limits.** Needs planes of different slope and direction (roofs), lines in opposite and crossing directions and, for the lever arm or range offset, two heights. Flat ground alone gives only the roll. The height part of the lever arm is the same as a height error of GNSS: only control finds it.

**Numerical care.** Reduce coordinates to the centre of each plane: otherwise $d\mathbf n$ and $dd$ are correlated to nearly 1.

**Example (derived).** Simulation: 80 m height, two lines in each of four directions, scan angles −30° to 30°, four planes (one level, three sloping by about 28°), 672 points, range noise 20 mm, true $\boldsymbol\beta=(0.0800°,-0.0500°,0.1200°)$. Start 0, 4 iterations: $\boldsymbol\beta=(0.08058°,-0.05200°,0.12283°)$, $\sigma=(3.3'',5.9'',20.8'')$.
**Second route.** Errors 2.1″, 7.2″, 10.2″ $=0.6,\,1.2,\,0.5\,\sigma$. RMS of residuals across the planes 17.1 mm: range noise times the cosine of the angle of incidence.

**Exact test (derived), repeatable to the digit.** The planes are taken as endless, so every shot can hit every plane; that is no real flight, but it tests every term.
- Boresight $\boldsymbol\beta=(0.0014,-0.0009,0.0021)$ rad, $B=R(\boldsymbol\beta)$; $\mathbf l^b=(0.10,0.05,0.20)$ m, known.
- Planes $j=0\dots3$: $\mathbf n=(0,0,1),(0.6,0,0.8),(0,0.6,0.8),(-0.6,0,0.8)$; $d=0,2,-1,3$ m.
- Shots $a=0\dots3$, $b,g=0,1,2$, each to every plane: 144. Heading $\psi=90°a$, roll and pitch 0; $\mathbf X_G=20(b-1)(\sin\psi,\cos\psi,0)+(0,0,100)$ m; $\theta=20°(g-1)$.
- Range $\rho=\dfrac{d-\mathbf n\cdot(\mathbf X_G+C\mathbf l^b)}{\mathbf n\cdot CB(0,\sin\theta,\cos\theta)^T}$, rounded to 1 mm, plus $5\,\big(((3a+2b+g+4j)\bmod5)-2\big)$ mm. The first two ($a=b=g=0$; $j=0,1$) are 106.249 and 81.347 m, the last 118.050 m.
- Unknown: $\boldsymbol\beta$ and all planes, start $\boldsymbol\beta=0$, true normals, $d=0$; equal weights.

Result after 3 steps: $\boldsymbol\beta=(0.00139672,-0.00089863,0.00202829)$ rad; $\sum v^2=0.00473503$ m²; redundancy $144+4-19=129$, $\hat\sigma_0=6.0585$ mm; $\sigma_\beta=1.99'',2.87'',19.86''$. Errors against the true values: $-0.68'',0.28'',-14.79''$, all below one $\sigma$: heading is the weak angle.
**Second route.** Normals written with two angles each instead of the constraint, partials by central differences: the same $\boldsymbol\beta$ and $\hat\sigma_0$ in all digits.
By eye: $\beta_x=0.05°$, $D=40$ m: 69.8 mm; $\beta_y=0.05°$, $H=100$ m: 174.5 mm.

**Sources.** Derivation from D.1; the two ways, by hand and by least squares, and their accuracy: [GLE] section 2. Plane method: [SKA] equations 1 to 3. Compared: the same condition $\mathbf n_j\cdot\mathbf X_i-d_j=0$ with trajectory, attitude, boresight and lever arm in it, the same unit constraint on the normal. Differences: [SKA] writes the boresight as $I$ plus a skew matrix (small angles, start value close), here it is updated exactly; [SKA] adds the range offset as a fourth unknown and gives residuals to all measured quantities (Gauss-Helmert, `03-adjustment.md`), here one weight per condition, which is the same to first order. Advice there: roofs of different slope and direction, two flying heights. Not checked against the publisher's copy: [GLE].

## D.4 Terrestrial laser scanner: observations and instrument errors

**Purpose.** Cartesian coordinates from range and two angles; corrects the axis errors.

**Inputs and outputs.** $\rho$ (m), horizontal direction $\theta$, elevation angle $\alpha$. Out: $\mathbf s$ in the scanner frame.

**Symbols.** $a_0$ range offset; $b_1$ collimation axis error; $b_2$ trunnion axis error; $c_0$ vertical circle index error; $\Delta$ = systematic part of the observation, observed = geometric + $\Delta$.

**Formulas.**
$$\rho=\sqrt{x^2+y^2+z^2}+\Delta\rho,\quad\theta=\operatorname{atan2}(y,x)+\Delta\theta,\quad\alpha=\operatorname{atan2}(z,\sqrt{x^2+y^2})+\Delta\alpha$$
$$\Delta\rho=a_0,\qquad\Delta\theta=b_1\sec\alpha+b_2\tan\alpha,\qquad\Delta\alpha=c_0$$
Corrected values $\rho_c=\rho-\Delta\rho$ and so on; $\mathbf s=\rho_c(\cos\alpha_c\cos\theta_c,\ \cos\alpha_c\sin\theta_c,\ \sin\alpha_c)$.
Further terms where the residuals show them: cyclic range error $a_3\sin\frac{4\pi}{\lambda}\rho+a_4\cos\frac{4\pi}\lambda\rho$ with $\lambda$ the shortest modulation wavelength (period $\lambda/2$); a sine and cosine of $2\theta$; scale of $\theta$; $c_2\sin\alpha$ for the eccentricity of the vertical circle.
Covariance: $\Sigma_{\mathbf s}=J\operatorname{diag}(\sigma_\rho^2,\sigma_\theta^2,\sigma_\alpha^2)J^T$, that is $\sigma_\rho$ along the ray, $\rho\sigma_\alpha$ upwards, $\rho\cos\alpha\,\sigma_\theta$ sideways.
*Panoramic scanners* turn by 180° only and scan "over the zenith": the second half has $\alpha>90°$, where $\sec\alpha<0$. This works like the second face of a total station (`02-observations.md` A) and makes $b_1$ visible.
*Self-calibration*: targets seen from several stations, unknown station pose (D.5), target coordinates and $a_0,b_1,b_2,c_0$; normal equations as B.7, B.8.

**Constants.** None.

**Accuracy and limits.** $\Delta\theta$ grows without limit near the zenith. $b_1$ is strongly correlated with the rotation about the vertical unless both halves ($\alpha<90°$ and $>90°$) are observed; $c_0$ with the tilt unless the inclinometer is used as observation [LI9]. Beam hits at flat angles and edges give false ranges that no axis model covers.

**Numerical care.** For a file with x, y, z only, $\theta$ and $\alpha$ must be rebuilt in the range of the instrument (second half $\alpha>90°$), or the sign of $b_1$ is wrong.

**Example (derived).** $\rho=25$ m, $\theta=40°$, $\alpha=35°$; $a_0=3$ mm, $b_1=40''$, $b_2=-146''$, $c_0=30''$ ($b_1,b_2$ as found for one instrument in [LI6]). $\Delta\theta=-53.399''$. Without correction (15.687672, 13.163520, 14.339411), with correction (15.683978, 13.167341, 14.334712): differences −3.69, +3.82, −4.70 mm.
**Second route.** Sideways $25\cos35°\cdot53.4''=5.30$ mm; upwards $25\cdot30''=3.64$ mm; ray 3 mm: $\sqrt{5.30^2+3.64^2+3^2}=7.10$ mm $=\sqrt{3.69^2+3.82^2+4.70^2}$.

**Sources.** [LI9] equations 1–9 (basic model); [LI6] tables 1, 2 and section 3 (further terms, $b_1,b_2$ of a Faro 880).

## D.5 Registration of scans by targets

**Purpose.** Pose of a scan from targets (spheres, checkerboards) with known coordinates or in common with another scan.

**Inputs and outputs.** $n\ge3$ targets $\mathbf s_i$ (scan) and $\mathbf X_i$. Out: $R,\mathbf t$, $\Sigma$.

**Symbols.** $\bar{\ }$ reduced to the centroid.

**Formulas.** $\mathbf X=R\mathbf s+\mathbf t$. Closed form: $H=\sum w_i\bar{\mathbf X}_i\bar{\mathbf s}_i^T=UDV^T$, $R=U\operatorname{diag}(1,1,\det(UV^T))V^T$, $\mathbf t=\bar{\mathbf X}-R\bar{\mathbf s}$. $\hat\sigma_0^2=\sum w|v|^2/(3n-6)$.
Least squares with small $\boldsymbol\omega$: rows $\big[-[R\mathbf s_i]_\times\ \ I\big]$, $l=\mathbf X_i-R\mathbf s_i-\mathbf t$, weight $(\Sigma_{X_i}+R\Sigma_{s_i}R^T)^{-1}$; $R\leftarrow R(\boldsymbol\omega)R$.
Scale: held at 1. A fitted scale different from 1 by more than its $\sigma$ (B.6) means $a_0$ of D.4, a scale of the EDM, or grid coordinates used as ground distances.
Levelled scanner (compensator on): only $\kappa$ and $\mathbf t$ unknown, two targets are enough; keep the tilt as observation with its $\sigma$ rather than fixing it.

**Constants.** None.

**Accuracy and limits.** Error at a place at distance from the centroid: B.6. Targets must surround the area of interest. Small residuals with three targets prove little ($r=3$).

**Numerical care.** Test all assignments of targets by comparing distances between targets first: they do not depend on the pose.

**Example (derived).** $\mathbf s$: (5,0,1), (0,8,−1), (−6,−2,0.5), (2,−7,2); $\mathbf X$: (104.3313, 202.4987, 51.0000), (95.9998, 206.9305, 49.0018), (95.8029, 195.2678, 50.5003), (105.2334, 194.9362, 51.9986). $\mathbf t=(100.000229,\,199.999954,\,50.000259)$; $R$ has $\omega,\varphi,\kappa=0.009628°,\,0.011525°,\,29.992918°$; $\hat\sigma_0=1.133$ mm, $r=6$.
**Second route.** Least squares form: same to $10^{-14}$. True values (100,200,50), 30°, errors of 1 to 2 mm were put in.

**Sources.** `03-adjustment.md` I.10 with $k=0$; derivation.

## D.6 Cloud to cloud: iterative closest point (ICP)

**Purpose.** Fine registration without targets.

**Inputs and outputs.** Source points $\mathbf s_i$, destination cloud with normals $\mathbf n$, start pose good to a fraction of the size of the features. Out: $R,\mathbf t$.

**Symbols.** $\mathbf q_i$ nearest destination point, $\mathbf p_i=R\mathbf s_i+\mathbf t$.

**Formulas.** Repeat:
1. $\mathbf p_i$ for a sample of source points; nearest $\mathbf q_i$ by a k-d tree.
2. Reject pairs: distance above a limit (three times the median of all), angle between normals above 20° to 45°, $\mathbf q_i$ on the border of the cloud.
3. *Point to point*: closed form D.5 of $(\mathbf p_i,\mathbf q_i)$. *Point to plane*: minimise $\sum\big((\mathbf p_i+\boldsymbol\omega\times\mathbf p_i+\mathbf t'-\mathbf q_i)\cdot\mathbf n_i\big)^2$, linear:
$$\big[(\mathbf p_i\times\mathbf n_i)^T\ \ \mathbf n_i^T\big]\begin{bmatrix}\boldsymbol\omega\\\mathbf t'\end{bmatrix}=(\mathbf q_i-\mathbf p_i)\cdot\mathbf n_i$$
4. $R\leftarrow R(\boldsymbol\omega)R$, $\mathbf t\leftarrow R(\boldsymbol\omega)\mathbf t+\mathbf t'$ with the **exact** $R(\boldsymbol\omega)$ of A.3.
5. Stop when the change of the RMS is below $10^{-6}$ of it or the step below 0.01 mm; at most 50 rounds.

Normal of a point: D.8 plane through its 10 to 30 neighbours.
Covariance: $\hat\sigma_0^2(A^TA)^{-1}$ is far too small, because pairs are not independent and share the roughness of the surface. Use $n_{\text{eff}}$: number of separate surface patches, not of points.

**Constants.** Limits in step 2 are usual choices.

**Accuracy and limits.** Point to point converges always, but to the nearest minimum, and slowly along planes; point to plane is much faster near the solution [LOW]. Undetermined: a plane (3 freedoms), two parallel walls, a corridor or a round tank. Look at the smallest eigenvalue of $A^TA$ and its vector: it names the movement that is free. Moved cars and leaves bias the result.

**Numerical care.** Reduce to the centroid and scale so that the size is about 1, so that angles and shifts are comparable [LOW].

**Example (derived).** Points (1,0,0), (0,1,0), (2,2,0), (0.5,0.5,0) with normal $z$; (0,1,1), (0,2,2) with $x$; (1,0,1), (2,0,2) with $y$. Moved by $\boldsymbol\omega=(0.002,-0.001,0.003)$, $\mathbf t=(0.010,-0.020,0.005)$; the $\mathbf q_i$ are other points of the moved planes. Step 1: (0.001998431, −0.001002933, 0.002995493; 0.010000653, −0.019999347, 0.005000113). Step 2 adds at most $4.5\cdot10^{-6}$, step 3 nothing.
**Second route.** The sum is the given movement; the quaternion of the result is (0.99999825, 0.001, −0.0005, 0.0015), half of $\boldsymbol\omega$.

**Sources.** [LOW] equations 1, 7–13 (its order of angles $R_zR_yR_x$; equal in first order). Point to point: [BMK] p. 243, equations 22 to 30: the same sum of squares and the same loop. It takes the rotation as the eigenvector of a $4\times4$ matrix (unit quaternion) instead of the singular value decomposition; both give the same minimum, `03-adjustment.md` I.10 has both. Not checked against the publisher's copy: [BMK].

## D.7 Error through a chain of scans; network of stations

**Purpose.** How registration errors add up; how a closed network cures it.

**Inputs and outputs.** Relative poses with covariances; out absolute poses with covariances.

**Symbols.** Station $i$ pose $(R_i,\mathbf t_i)$; relative pose $k\to i$: $R_{ik}=R_i^TR_k$, $\mathbf t_{ik}=R_i^T(\mathbf t_k-\mathbf t_i)$.

**Formulas.** *Chain.* $R_k=R_{k-1}R_{k-1,k}$, $\mathbf t_k=\mathbf t_{k-1}+R_{k-1}\mathbf t_{k-1,k}$. Straight chain of $k$ steps of length $L$, per joint $\sigma_t$ and $\sigma_\omega$, sideways error at the end:
$$\sigma_{\perp}^2=k\,\sigma_t^2+\sigma_\omega^2L^2\,\frac{k(k+1)(2k+1)}6$$
It grows like $k^{3/2}$ once the angles decide.
*Network, best form*: all targets, planes and stations in one adjustment: unknown $(\boldsymbol\omega_i,\mathbf t_i)$ and target coordinates $\mathbf X_j$; rows of D.5 with $-I$ at $\mathbf X_j$; structure of B.7, solution B.8; control as observations B.11.
*Network from pairwise results* ("pose graph"): observation $(\tilde R_{ik},\tilde{\mathbf t}_{ik})$ with $\Sigma_{ik}$; residuals
$$\mathbf e_\omega=\boldsymbol\theta\big(\tilde R_{ik}^TR_i^TR_k\big),\qquad\mathbf e_t=R_i^T(\mathbf t_k-\mathbf t_i)-\tilde{\mathbf t}_{ik}$$
Partials for $R_i\leftarrow R_iR(\boldsymbol\delta_i)$: $\partial\mathbf e_\omega/\partial\boldsymbol\delta_k=I$, $\partial\mathbf e_\omega/\partial\boldsymbol\delta_i=-R_k^TR_i$ (small $\mathbf e_\omega$), $\partial\mathbf e_t/\partial\mathbf t_k=R_i^T$, $\partial\mathbf e_t/\partial\mathbf t_i=-R_i^T$, $\partial\mathbf e_t/\partial\boldsymbol\delta_i=[R_i^T(\mathbf t_k-\mathbf t_i)]_\times$. One station or control removes the datum defect of 6.
Loop of $n$ equal joints, shifts only: misclosure $w$ is shared equally, $\sigma$ of station $k$ is $\sigma_t\sqrt{k(n-k)/n}$.

The partials of $\mathbf e_\omega$ are exact for $\mathbf e_\omega=0$; for larger residuals multiply both by $I+\frac12[\mathbf e_\omega]_\times$ (first order).

**Constants.** None.

**Accuracy and limits.** Test the closure of every loop before the adjustment: expected $\sigma_t\sqrt n$ and $\sigma_\omega\sqrt n$. Covariances from ICP are too small (D.6): scale them by the closures.

**Numerical care.** Normalise quaternions or re-orthogonalise after long chains.

**Example (derived).** $\sigma_t=2$ mm, $\sigma_\omega=5''$, $L=20$ m: after 1, 5, 10 joints 2.06, 5.74, 11.42 mm. Loop of 10 joints, shifts only: middle station $2\sqrt{2.5}=3.16$ mm against $2\sqrt5=4.47$ mm in the open chain. Loop of four shifts in X: 10.002, 5.001, −10.003, −4.994 m: closure +6 mm, correction −1.5 mm each: 10.0005, 4.9995, −10.0045, −4.9955.
**Second route.** $k=10$: $\sqrt{10\cdot4+(0.4848)^2\cdot385}=\sqrt{40+90.5}=11.42$. Sum of the corrected loop: 0. Partials of the pose graph against central differences, at a residual of 0.0027 rad: with the factor the difference is below $5.3\cdot10^{-7}$, without it 0.001.

**Sources.** Pose graph: [GRI] has the same residual (relative pose measured against computed), the same sparse normal equations with two blocks per observation, one pose held, and updates by small increments; its 3D partials are for quaternions, so the ones here are a derivation, checked numerically. Chain: derivation.

## D.8 Fitting planes, spheres, cylinders

**Purpose.** Targets, walls, floors, pipes, tanks from points; normals for D.6.

**Inputs and outputs.** $n$ points; out parameters, residuals at right angles to the surface, $\hat\sigma_0$.

**Symbols.** $\bar{\mathbf X}$ centroid; $\mathbf n$ normal; $\mathbf x_0,r$ centre and radius; $\mathbf a$ axis.

**Formulas.** *Plane*, closed form: $M$ = rows $(\mathbf X_i-\bar{\mathbf X})^T=USV^T$; $\mathbf n$ = last column of $V$; $d=\mathbf n\cdot\bar{\mathbf X}$; $\hat\sigma_0=s_3/\sqrt{n-3}$. Equal to the eigenvector of the smallest eigenvalue of $M^TM$.
*Sphere*, start: linear system $2\mathbf x_0\cdot\mathbf X_i+g=|\mathbf X_i|^2$, $r=\sqrt{g+|\mathbf x_0|^2}$. Then iterate with $D_i=|\mathbf X_i-\mathbf x_0|$: rows $\big[-(\mathbf X_i-\mathbf x_0)^T/D_i\ \ -1\big]$, $l=-(D_i-r)$. $r_{red}=n-4$. Known radius: drop the last column.
*Cylinder*: turn the points so that the axis is close to $z$ (start: axis = direction in which the normals of the points have the smallest eigenvalue, $\sum\mathbf n_i\mathbf n_i^T$; $x_0,y_0,r$ from a circle fit). Unknown $x_0,y_0,a,b,r$; axis point $(x_0,y_0,0)$, direction $\mathbf a=(a,b,1)/|\cdot|$, $\mathbf D_i=\mathbf X_i-\mathbf x_0$:
$$D_i=|\mathbf D_i\times\mathbf a|,\quad\mathbf m_i=\frac{\mathbf D_i-(\mathbf D_i\cdot\mathbf a)\mathbf a}{D_i},\quad\text{row }\approx\big[-m_x\ \ -m_y\ \ -m_xz_i\ \ -m_yz_i\ \ -1\big],\quad l=-(D_i-r)$$
The row is exact for $a=b=0$; for small tilts it converges to the same result, because $l$ is exact. $r_{red}=n-5$.

**Constants.** None.

**Accuracy and limits.** The linear sphere solution is biased when only a small cap is seen. A cap of less than a quarter of the sphere leaves radius and distance strongly correlated: fix the known radius. Scanned spheres are drawn away from the centre by edge hits: remove points near the outline.

**Numerical care.** Reduce to the centroid first. Robust start by RANSAC (F.2). `z = a + bx + cy` is not the same as the plane fit above: it minimises vertical residuals and fails for walls.

**Example (derived).** *Plane*: (0,0,1.002), (4,0,1.397), (0,3,0.849), (4,3,1.252), (2,1.5,1.126): $\mathbf n=(-0.099137,\,0.049361,\,0.993849)$, $d=0.994047$, residuals 1.79, −2.19, −2.19, 1.79, 0.80 mm, $\hat\sigma_0=2.880$ mm.
*Sphere*, centre reduced by (10,20,2): (0.0729,0,0), (0,0.0722,0), (0,0,0.0730), (0.0433,0.0581,0), (0.0436,0.0002,0.0577), (0,−0.0433,0.0581): linear start (0.2255, −0.1526, 0.1178), $r=72.4547$ mm; final $(0.2161,\,-0.1608,\,0.1022)$, $r=72.4661$ mm, $\hat\sigma_0=0.451$ mm, $\sigma_r=0.60$ mm.
*Cylinder*: (0.2510,0,0), (0.1345,0.1956,1), (−0.1050,0.1765,2), (−0.2510,0,0), (−0.1150,−0.2365,1), (0.1445,−0.2556,2), (0.2374,0.0855,2), (−0.2156,0.1245,0): start 0,0,0,0,0.25: $x_0=-0.000045$, $y_0=-0.002319$, $a=0.010331$, $b=-0.018374$, $r=0.249982$; $\hat\sigma_0=1.038$ mm, $r_{red}=3$.
**Second route.** Plane by regression: $z=1.00020+0.09975x-0.049667y$, normal equal to $10^{-6}$. Sphere and cylinder were made with centre 0, $r=72.5$ mm and tilt (0.01, −0.02), $r=250$ mm with errors of 0.3 to 1 mm.

**Sources.** [SHK] section 2 (plane), sections 3.3 and 3.6 (distance functions of sphere and cylinder); starts and short rows: derivation.

## D.9 Ground filtering, in outline

**Purpose.** Separates ground from plants and buildings; the base of a DTM.

**Inputs and outputs.** Last (and only) returns; out class ground (2 in LAS) or not.

**Symbols.** $d$ distance to the facet; $\alpha_k$ angle at corner $k$.

**Formulas.** *Progressive densification of a triangulation* [AXE]:
1. Remove points far below their neighbours (multipath).
2. Seeds: lowest point in each cell of a grid whose size is that of the largest building, 50 to 100 m in the paper; triangulate (E.1).
3. For each facet and each point over it: $d=|\mathbf n\cdot(\mathbf p-\mathbf A)|$ and $\alpha_k=\sin^{-1}\big(d/|\mathbf p-\mathbf V_k|\big)$ for the three corners. Accept at most one point per facet and round, if $d$ and the angles are below limits.
4. The limits come from the data: medians of the facet angles and height differences of the current triangulation, new in each round.
5. At edges ($d>d_{max}$) mirror the point at the nearest corner and test it there.
6. Until no point is added.

*Cloth simulation* [CSF]: turn the cloud upside down and let a grid of particles fall on it. Per step, only vertical, for movable particles:
$$z_{t+1}=z_t+(1-\eta)(z_t-z_{t-1})+g\,\Delta t^2$$
then pull neighbours together by a part of their height difference (more for stiffer cloth), stop particles that touch the surface. End when the largest movement is small or after 500 steps. Ground = points within a limit of the cloth.

**Constants.** [CSF], as in the code: cell 1 m, limit 0.5 m, $\Delta t=0.65$, at most 500 steps, rigidness 3; damping and gravity as in the code.

**Accuracy and limits.** Every filter cuts off sharp ridges or leaves low bushes. Large roofs need a larger seed grid. Bridges are kept or removed at random. The result must be looked at, and tested by check points under plants (D.11).

**Numerical care.** The published code multiplies gravity by $\Delta t^2$ once when it is set and once in each step.

**Example (derived).** Facet (0,0,10), (40,0,11), (0,40,12), point (15,10,11.6): $d=0.7239$ m, angles 2.292°, 1.540°, 1.237°. With limits 1.0 m and 6° it is ground. Cloth, gravity 0.2 and damping 0.01 as in the code, first steps from rest: 0.03570, 0.10675, 0.21278 m down.
**Second route.** Vertical distance $11.6-(10+0.025\cdot15+0.05\cdot10)=0.725$; times the cosine of the slope $1/\sqrt{1+0.025^2+0.05^2}$: 0.7239.

**Sources.** [AXE] sections 3.1–3.4. [CSF]: **library source code only** (the paper, W. Zhang and others, Remote Sensing 8(6), 2016, 501, was not readable), see "Not confirmed".

## D.10 Point files: LAS 1.4 and E57

**Purpose.** What a reader must do right before any mathematics.

**Inputs and outputs.** File; out coordinates, attributes, coordinate system.

**Symbols.** $I$ integer in the file, $s$ scale, $o$ offset.

**Formulas.** The byte layout is in `docs/research/formats/04-point-clouds-and-imagery.md` (LAS section 4, E57 section 4). Computation:
$$\text{LAS and E57 ScaledInteger: }X=I\,s+o;\qquad I=\operatorname{round}\Big(\frac{X-o}s\Big),\quad|I|<2^{31}\text{ in LAS}$$
Rounding error $s/\sqrt{12}$ (standard deviation). Choose $s\le\sigma/3$, for survey work 0.001 m or 0.0001 m, and $o$ = rounded centre of the data.
E57: a scan has its own pose, unit quaternion $(w,x,y,z)$ and translation: $\mathbf X=R(q)\mathbf s+\mathbf t$ with A.3. Spherical data: $\mathbf s=\rho(\cos\alpha\cos\theta,\cos\alpha\sin\theta,\sin\alpha)$.
E57 angles are in rad: $\theta$ azimuth, anticlockwise from $+x$; $\alpha$ elevation above the $xy$ plane, so the zenith angle is $\frac\pi2-\alpha$. A missing pose means identity.
A reader must: take the 64-bit counts of LAS 1.4; when a **non-zero** legacy count differs from them, the specification (1.4 R16) says to use the legacy value and to report the error; versions 1.0 to 1.3 have only the legacy counts, and stale counts occur in real files, so compare with the file size too; read WKT when the global encoding bit 4 (value 16) is set, else GeoTIFF keys; tell horizontal and vertical units apart; keep the flags "withheld", "synthetic", "overlap"; treat GPS time by bit 0 (clear: seconds of the GPS week; set: adjusted standard time $=\text{GPS time}-10^9$ s; in LAS 1.5 bit 6 set as well: GPS time $-\,10^6\times$ the Time Offset of the header); never guess a missing coordinate system.

**Constants.** $10^9$ s.

**Accuracy and limits.** LAS with $s=0.001$ covers ±2147 km around $o$. Single-precision E57 with large coordinates loses millimetres to decimetres: at 500 000 m the step is 0.03125 m.

**Numerical care.** Compute $I\,s+o$ in double precision; do not scale twice when writing back: keep $s$ and $o$ of the input.

**Example (derived).** $o=(500000,\,4700000)$, $s=0.001$: $X=523456.789$ → $I=23456789$; $Y=4712345.678$ → 12345678. **Second route.** $12345678\cdot0.001+4700000=4712345.678$. In double precision $(4712345.678-4700000)/0.001=12345678.0000003$: hence round, not cut.

**Sources.** The formats document, which read LAS 1.4 R16 (2025) and the E57 material; rounding: derivation.

## D.11 Accuracy report for lidar

**Purpose.** NVA, VVA and precision as [ASPRS] wants them.

**Inputs and outputs.** Check points in open and in vegetated ground, surface from the ground points; out statement.

**Symbols.** NVA, VVA: vertical accuracy without and with vegetation.

**Formulas.** Height of the surface at the check point: E.2 in the triangulation of the ground points, not the nearest point. $d_i=Z_{\text{surface}}-Z_{\text{check}}$.
$$\mathrm{NVA}:\ \mathrm{RMSE}_V=\sqrt{\mathrm{RMSE}_{V1}^2+\mathrm{RMSE}_{V2}^2}\ \text{(B.15), compared with the class}$$
VVA: the same computation over the vegetated check points, reported "as found", without pass or fail.
Precision for class $\#$ cm: within a swath, difference of the highest and lowest surface on flat hard ground $\le0.60\,\#$; swath to swath $\mathrm{RMSD}_Z\le0.80\,\#$, largest difference $\le1.60\,\#$ (cell size twice the point spacing).
Mean difference: to be explained above 25 % of the wanted RMSE. Blunder: above 3 times. Number of points: B.15.

**Constants.** 0.60, 0.80, 1.60 of table 7.2.

**Accuracy and limits.** Edition 1 (2014) used 95 % values, NVA $=1.96\,\mathrm{RMSE}_z$ and VVA = 95th percentile: old contracts still ask for them. Edition 2 has dropped both. Control and check points for lidar must be twice as accurate as the product (7.11).

**Numerical care.** None.

**Example (published rule, derived numbers) [ASPRS] table 7.2.** Class 10 cm: within swath 6 cm, swath to swath 8 cm RMSD, largest 16 cm; check survey 5 cm or better. A fit of 6.0 cm with check points of 2.0 cm: $\sqrt{36+4}=6.32$ cm: passes.
**Second route.** $6.32^2=40$.

**Sources.** [ASPRS] 7.2, 7.4 with table 7.2, 7.8, 7.11, 7.15. The values of Edition 1 are quoted in the text of Edition 2. Not checked against the publisher's copy: [ASPRS].

---

# E. Surfaces

The elements (in-circle determinant, plane of a triangle, contour through a triangle, prism on a triangle, average end area) are in `04-cogo.md` G.6 to G.8. Here: what is needed beyond them.

## E.1 Delaunay triangulation, constraints, safe predicates

**Purpose.** Triangulated surface (TIN) from points, breaklines and a boundary, that never loops or crosses.

**Inputs and outputs.** Points $(X,Y,Z)$, segments, boundary and holes as closed rings. Out: triangles with neighbours.

**Symbols.** $o(\mathbf a,\mathbf b,\mathbf c)$ orientation; $\iota(\mathbf a,\mathbf b,\mathbf c,\mathbf d)$ in-circle, both in `04-cogo.md` G.6; $\epsilon=2^{-53}$.

**Formulas.** *Delaunay by edge flips.* For the two triangles $(\mathbf a,\mathbf b,\mathbf c)$ and $(\mathbf c,\mathbf b,\mathbf d)$ at an edge $\mathbf b\mathbf c$: if $\iota(\mathbf a,\mathbf b,\mathbf c,\mathbf d)>0$ replace the edge by $\mathbf a\mathbf d$; test the four outer edges again. Ends for any order.
*Insert a point*: find its triangle by walking (step over the edge for which $o<0$), split it into three (on an edge: four), flip.
*Constraint* $\mathbf p\mathbf q$: (1) collect the edges that cross it: $o(\mathbf p,\mathbf q,\cdot)$ has different signs at their ends and $o$ of the edge has different signs for $\mathbf p,\mathbf q$; (2) take one, if its quadrilateral is convex flip it, else put it at the end of the list; if the new edge still crosses, put it back; (3) when none is left mark $\mathbf p\mathbf q$ as fixed; (4) flip the new, unfixed edges by the in-circle test. Fixed edges are never flipped: the result is the constrained Delaunay triangulation. A point that lies on $\mathbf p\mathbf q$ splits the constraint.
*Boundary, holes*: after all constraints remove the triangles reached from outside (or from a point in the hole) without crossing a fixed edge.
*Safe sign.* Compute
$$D=(a_x-c_x)(b_y-c_y)-(a_y-c_y)(b_x-c_x),\qquad M=|(a_x-c_x)(b_y-c_y)|+|(a_y-c_y)(b_x-c_x)|$$
If $|D|>4\epsilon M$ the sign is right; else compute again exactly (rational numbers, or integers when coordinates are first rounded to a grid of $10^{-4}$ m: 40-bit coordinates need 82 bits for $o$ and 164 for $\iota$). In-circle: the same with a bound $\approx16\epsilon$ times the sum of the absolute products.

**Constants.** $\epsilon=1.1102230246\cdot10^{-16}$.

**Accuracy and limits.** One wrong sign can break the whole triangulation, not only one triangle [SHW]. Constraints that cross need a computed intersection with **one** height: decide which line rules. Vertical walls are not possible in a TIN: offset the lower edge by a few millimetres.

**Numerical care.** A tolerance ("zero if below $10^{-9}$") is not a remedy: it makes answers contradict each other. Remove duplicates, with a rule for different heights.

**Example (derived).** $\mathbf a=(0.5+3\cdot2^{-53},\,0.5+5\cdot2^{-53})$, $\mathbf b=(12,12)$, $\mathbf c=(24,24)$. In double precision $D=0$: "on the line". Exact: $D=+2.6645\cdot10^{-15}$, to the left. $M\approx564$, $4\epsilon M=2.5\cdot10^{-13}$: the test sends it to the exact computation.
Constraint: A (0,0), B (10,−1), C (20,0), D (10,1). Circle through A, B, D has centre (5.05, 0) and radius 5.05; C is 14.95 away: the Delaunay edge is BD. A breakline AC crosses it, the quadrilateral is convex: flip, triangles ABC and ACD.
**Second route.** $D=12\,(a_y-a_x)=12\cdot2\cdot2^{-53}=2.6645\cdot10^{-15}$.

**Sources.** [SHW] section 4 (predicates, adaptive sign, failure by one wrong in-circle test); factor 4 is a rounded-up bound derived for this document, [SHW] has sharper ones. Constraint: [SHB] section 1 describes the usual method: delete all triangles that the segment crosses and triangulate the two holes, one on each side, again. For this second step take the edge $\mathbf p\mathbf q$ of the hole, choose the hole's corner $\mathbf r$ whose circle through $\mathbf p,\mathbf q,\mathbf r$ contains no other corner, and repeat for the edges $\mathbf p\mathbf r$ and $\mathbf r\mathbf q$. The result is the same triangulation as by flips, except where four points lie on one circle. The order of flips given above is a derivation.

## E.2 Height from a triangulation

**Purpose.** $Z$, slope and precision at any position.

**Inputs and outputs.** Triangle, $\mathbf p$; out $Z$, $\sigma_Z$.

**Symbols.** $\lambda_k$ barycentric coordinates.

**Formulas.**
$$\lambda_1=\frac{o(\mathbf p,\mathbf p_2,\mathbf p_3)}{o(\mathbf p_1,\mathbf p_2,\mathbf p_3)},\ \lambda_2=\frac{o(\mathbf p_1,\mathbf p,\mathbf p_3)}{o(\mathbf p_1,\mathbf p_2,\mathbf p_3)},\ \lambda_3=1-\lambda_1-\lambda_2,\qquad Z=\sum\lambda_kZ_k$$
Inside when all $\lambda\ge0$. Precision, independent points: $\sigma_Z^2=\sigma_z^2\sum\lambda_k^2$ (+ $|\mathbf g|^2\sigma_{XY}^2\sum\lambda_k^2$ for errors in position); $\sum\lambda^2$ is 1 at a corner, $\frac13$ at the centroid, $\frac12$ on average. Common errors are added after, not reduced.

**Constants.** None.

**Accuracy and limits.** To $\sigma_Z$ comes the error of the plane against the real ground: E.9.

**Numerical care.** Use $\lambda$ also to interpolate colour or intensity.

**Example (derived).** Triangle of `04-cogo.md` G.6, $\mathbf p=(12,7)$: $\lambda=(0.366667,\,0.283333,\,0.350000)$, $Z=101.483333$; $\sigma_z=20$ mm: $\sigma_Z=11.61$ mm.
**Second route.** Gradient form: $100+0.133333\cdot12-0.016667\cdot7=101.483333$.

**Sources.** Derivation.

## E.3 Gridding: inverse distance, bilinear, natural neighbour

**Purpose.** Values on a raster from scattered points; value between raster cells.

**Inputs and outputs.** Points $(\mathbf x_i,Z_i)$, target $\mathbf x$; out $Z$.

**Symbols.** $d_i=|\mathbf x-\mathbf x_i|$; $w_i$ weights.

**Formulas.**
*Inverse distance*: $Z=\sum w_iZ_i/\sum w_i$, $w_i=d_i^{-p}$, usually $p=2$; $d_i=0$: $Z=Z_i$. Use the nearest 8 to 12 points, or two in each quadrant.
*Bilinear in a cell* with fractions $u,v$: $Z=(1-u)(1-v)Z_{00}+u(1-v)Z_{10}+(1-u)vZ_{01}+uvZ_{11}$.
*Natural neighbour (Sibson)*: insert $\mathbf x$ into the Voronoi diagram; $w_i$ = area that its new cell takes from the old cell of $\mathbf x_i$. Computation: cell of $\mathbf x$ = polygon cut by the half planes $(\mathbf x_i-\mathbf x)\cdot\mathbf q\le\frac12(|\mathbf x_i|^2-|\mathbf x|^2)$; this polygon cut by the half planes of the old cell $i$ against all other points; area by the coordinate formula. Property: $\sum w_i\mathbf x_i/\sum w_i=\mathbf x$, so planes are reproduced exactly.

**Constants.** None.

**Accuracy and limits.** Inverse distance makes flat spots at each point, never exceeds the data, does not reproduce a slope: not for ground models. Natural neighbour: no parameter, follows the density, stays within the range of its neighbours, no ridges that the data does not have; not defined outside the hull. None of them knows breaklines: triangulation (E.2) does.

**Numerical care.** Reduce coordinates to the target before the areas.

**Example (derived).** (0,0) 100; (10,0) 101; (0,10) 102; (10,10) 104; target (4,3).
Inverse distance: $p=1$: 101.428891; $p=2$: 101.119487; $p=3$: 100.843858. Bilinear: 101.120. Natural neighbour: cell with corners (−0.625,5), (5,−2.5), (8.75,5), (5,8.214286), area 50.223214; taken areas 21.093750, 14.062500, 9.040179, 6.026786; weights 0.42, 0.28, 0.18, 0.12: 101.120000.
**Second route.** The weights give back $\sum w\mathbf x_i=(4,3)$. On a square the natural neighbour weights equal the bilinear ones, 0.6·0.7 and so on.

**Sources.** Natural neighbour, idea and properties: [ESN], which names Sibson 1981. Computation by half planes: derivation.

## E.4 Kriging, in outline

**Purpose.** Best linear unbiased interpolation with an error for each value, when the spatial correlation is known.

**Inputs and outputs.** Points, variogram model; out $Z$, kriging variance.

**Symbols.** $\gamma(h)$ semivariogram; $a$ range; $c$ sill; $c_0$ nugget; $\mu$ Lagrange multiplier.

**Formulas.** *Empirical variogram*: for classes of distance $h$ with $n_h$ pairs $\hat\gamma(h)=\frac1{2n_h}\sum(Z_i-Z_j)^2$, up to half the size of the area, at least 30 pairs in a class.
*Models*: spherical $c\,(1.5\frac ha-0.5\frac{h^3}{a^3})$ for $h\le a$, else $c$; exponential $c\,(1-e^{-3h/a})$; Gaussian $c\,(1-e^{-3h^2/a^2})$; power $c\,h^w$, $0<w<2$; plus nugget $c_0$ for $h>0$. Fit by least squares with weights $n_h/\gamma^2$.
*Ordinary kriging*: solve
$$\begin{bmatrix}\gamma(\mathbf x_i-\mathbf x_j)&\mathbf 1\\\mathbf 1^T&0\end{bmatrix}\begin{bmatrix}\mathbf w\\\mu\end{bmatrix}=\begin{bmatrix}\gamma(\mathbf x_i-\mathbf x)\\1\end{bmatrix},\qquad Z=\sum w_iZ_i,\quad\sigma_K^2=\sum w_i\gamma(\mathbf x_i-\mathbf x)+\mu$$

**Constants.** 3 in the exponential and Gaussian models: 95 % of the sill at the "practical range" $a$.

**Accuracy and limits.** $\sigma_K$ depends on the variogram and the positions only, not on the heights. Ground with a trend needs universal kriging (polynomial terms beside the 1). The Gaussian model without a nugget makes the system nearly singular [KGS].

**Numerical care.** Use the nearest 12 to 30 points. $\gamma(0)=0$ on the diagonal even with a nugget.

**Example (derived).** Points and target of E.3, spherical, $c_0=0.01$, $c=0.99$, $a=20$. Right side 0.373516, 0.489406, 0.576197, 0.646062; matrix $\gamma(10)=0.690625$, $\gamma(14.142)=0.885045$. $\mathbf w=(0.427162,\,0.275843,\,0.177779,\,0.119215)$, $\mu=-0.045278$; $Z=101.108263$, $\sigma_K^2=0.428729$.
**Second route.** Covariance form $C=1-\gamma$ with the mean estimated by weighted least squares: 101.108263 and 0.428729.

**Sources.** Models: [KGS] p. 17. Semivariogram and meaning of the error: [WSP]. System of equations: derivation (minimum variance under $\sum w=1$).

## E.5 Contours from a triangulation and from a grid; smoothing

**Purpose.** Contour lines that belong to the surface.

**Inputs and outputs.** TIN or grid, levels; out polylines.

**Symbols.** Cell corners $z_{00},z_{10},z_{01},z_{11}$, $D_z=z_{00}+z_{11}-z_{10}-z_{01}$.

**Formulas.** *TIN*: `04-cogo.md` G.7.
*Grid*: crossing on each edge by linear interpolation. Two crossings: join. Four crossings (corners alternate): saddle value of the bilinear surface
$$z_S=\frac{z_{00}z_{11}-z_{10}z_{01}}{D_z}\quad\text{at }u=\frac{z_{00}-z_{01}}{D_z},\ v=\frac{z_{00}-z_{10}}{D_z}$$
If the level is below $z_S$ the two high corners are connected, the lines cut off the two low corners; above $z_S$ the other way round.
*Smoothing*. Safe: smooth the **surface** within its tolerance, then contour. Risky: a spline through contour points. Test after smoothing: no crossing between levels, no crossing of breaklines, distance to the original line at most $\sigma_Z/\text{slope}$.

**Constants.** None.

**Accuracy and limits.** Smoothed lines look better than the data are. At kerbs, walls and ditches do not smooth at all.

**Numerical care.** Level equal to a corner value: as in `04-cogo.md` G.7.

**Example (derived).** $z_{00}=10$, $z_{10}=14$, $z_{01}=15$, $z_{11}=11$, level 12.4: crossings $(0.600,0)$, $(0,0.480)$, $(1,0.533333)$, $(0.650,1)$; $z_S=12.5$ at (0.625, 0.5): lines $(0.6,0)$–$(0,0.48)$ and $(1,0.5333)$–$(0.65,1)$.
Smoothing: heights 100, 100, 100, 102 at equal steps; a Catmull-Rom spline between the second and third gives 99.852 at two thirds: 15 cm below ground that is flat.
**Second route.** Bilinear value at (0.625,0.5): $0.5\,(0.375\cdot10+0.625\cdot14)+0.5\,(0.375\cdot15+0.625\cdot11)=12.5$.

**Sources.** Derivation.

## E.6 Slope and aspect

**Purpose.** Steepness and downhill direction.

**Inputs and outputs.** Triangle (`04-cogo.md` G.6) or a 3 × 3 window $a,b,c/d,e,f/g,h,i$ (top row north), cell $\Delta$. Out: slope, azimuth downhill.

**Symbols.** $z_x$ to the east; $z_s$ to the south.

**Formulas.** Window with weights 1, 2, 1 (as Esri):
$$z_x=\frac{(c+2f+i)-(a+2d+g)}{8\Delta},\qquad z_s=\frac{(g+2h+i)-(a+2b+c)}{8\Delta}$$
Slope $\tan^{-1}\sqrt{z_x^2+z_s^2}$; percent $100\sqrt{\cdot}$; aspect (azimuth of the fall) $\operatorname{atan2}(-z_x,\,z_s)$ in $[0°,360°)$, none when both are 0.
Four neighbours only: $z_x=(f-d)/2\Delta$, $z_s=(h-b)/2\Delta$.
Precision for independent $\sigma_z$: $\sigma_{z_x}=\sigma_z\sqrt{12}/(8\Delta)=0.433\,\sigma_z/\Delta$; four neighbours $0.707\,\sigma_z/\Delta$.

**Constants.** None.

**Accuracy and limits.** Values depend on the cell size: state it. On nearly flat ground the aspect is noise: $\sigma_{\text{aspect}}\approx\sigma_{z_x}/\tan(\text{slope})$ rad.

**Numerical care.** Same units for height and plan (feet and metres are often mixed).

**Example 1 (published) [ESS].** Window 50, 45, 50 / 30, 30, 30 / 8, 10, 10, $\Delta=5$: $z_x=0.05$, $z_s=-3.8$, slope 75.25762°. Recomputed: 75.257658°.
**Example 2 (published) [ESA].** Window 101, 92, 85 / 101, (92), 85 / 101, 91, 84, cell size not divided: $z_x=-8.125$, $z_s=-0.375$, aspect 92.64°. By the formula here: $\operatorname{atan2}(8.125,-0.375)=92.643°$.
Four neighbours in example 1: 74.055°.
**Second route.** Slope as the angle between the normal $(-z_x,-z_s,1)$ and the vertical: $\arccos(1/\sqrt{1+0.05^2+3.8^2})=75.257658°$. Aspect in its quadrant: $90°+\arctan(0.375/8.125)=92.643°$.

**Sources.** [ESS], [ESA]; precision: derivation.

## E.7 Volumes between surfaces and their uncertainty

**Purpose.** Cut, fill, stockpiles with a statement of precision.

**Inputs and outputs.** Two surfaces or sections; covariances; out $V$, $\sigma_V$.

**Symbols.** $h$ height difference; $a_j$ share of area of point $j$; $A$ total area.

**Formulas.** Prisms, grid, average end area, prismoidal formula: `04-cogo.md` G.8. Linear form of all of them:
$$V=\sum_ja_jh_j,\qquad\text{TIN: }a_j=\tfrac13\sum_{\triangle\ni j}A_\triangle,\qquad\text{grid: }a_j=\Delta^2\cdot(\tfrac14,\tfrac12,1)\ \text{corner, edge, inside}$$
$$\sigma_V^2=\underbrace{\sigma_z^2\sum a_j^2}_{\text{random}}+\underbrace{\sigma_z'^2\sum_{jk}a_ja_k\varrho(d_{jk})}_{\text{correlated}}+\underbrace{A^2\sigma_{b}^2}_{\text{common}}+\sigma_{\text{model}}^2$$
Random part for $n$ equal shares $A\sigma_z/\sqrt n$. $\sigma_b$: common height error of one epoch against the other (control, GNSS, registration): $\sqrt{\sigma_{b1}^2+\sigma_{b2}^2}$. Model part: $\frac23A\cdot$(largest error of E.9) as a bound with one sign for a surface curved in one direction. Boundary: length $\ell$, mean height there $h_\ell$, position error $\sigma_\ell$ common: $\ell\,h_\ell\,\sigma_\ell$.
Sections: $\sigma_V^2=\sum L_j^2\sigma_{A_j}^2$ with $L_j$ half the distance to both neighbours.

**Constants.** None.

**Accuracy and limits.** With dense clouds the random part vanishes; the common part stays. $\sigma_b=10$ mm on 1 ha is 100 m³. Report the base surface: for stockpiles the unknown floor is often the largest error.

**Numerical care.** Sum cut and fill apart.

**Example (published) [WIK].** Sections 40, 42, 19, 34 m² at 50 m: $2050+1525+1325=4900$ m³ by average end area.
**Example (derived).** Grid $5\times5$ points, $\Delta=5$ m, $A=400$ m²; $\sigma_z=20$ mm: random $0.02\sqrt{\sum a^2}=1.75$ m³ ($A\sigma/\sqrt{25}=1.60$); with correlation $e^{-d/5\,\mathrm m}$ 3.49 m³; common $\sigma_b=10$ mm: 4.00 m³.
**Second route.** $\sum a_j^2=25^2(9\cdot1+12\cdot\frac14+4\cdot\frac1{16})=7656.25$; root 87.5; times 0.02 $=1.75$.

**Sources.** [WIK]; error terms: derivation from `03-adjustment.md` A.4.

## E.8 Profiles and cross sections

**Purpose.** Cuts through a surface along an alignment and across it.

**Inputs and outputs.** Surface, polyline or alignment (`04-cogo.md` B, F), section stations, half width. Out: $(s,Z)$; $(q,Z)$ with offset $q$, right positive.

**Symbols.** $t$ parameter on the cutting segment $\mathbf p+t(\mathbf q-\mathbf p)$.

**Formulas.** Exact cut of a TIN: for each triangle edge $\mathbf a\mathbf b$ crossed by the segment
$$t=\frac{o(\mathbf a,\mathbf b,\mathbf p)}{o(\mathbf a,\mathbf b,\mathbf p)-o(\mathbf a,\mathbf b,\mathbf q)},\qquad u=\frac{o(\mathbf p,\mathbf q,\mathbf a)}{o(\mathbf p,\mathbf q,\mathbf a)-o(\mathbf p,\mathbf q,\mathbf b)},\qquad Z=Z_a+u(Z_b-Z_a)$$
Sort by $t$, add the end points by E.2: a broken line without loss. Grid: cut at all cell borders, not at fixed steps.
Cross section at station $s$: direction at right angles to the alignment, points $\mathbf c(s)+q\,\mathbf r(\theta)$. Area between ground and design: coordinate formula on the closed polygon $(q,Z)$; where the lines cross, split into cut and fill.

**Constants.** None.

**Accuracy and limits.** On curves sections at the inside overlap: volume correction in `04-cogo.md` G.8. From a point cloud directly: take points within $\pm w$ of the plane; on ground with slope $\alpha$ along the alignment this adds up to $w\tan\alpha$.

**Numerical care.** A segment along a triangle edge gives double points: keep one.

**Example (derived).** Section polygon $(q,Z)$: ground (−8,0), (0,0.40), (9,0.67); design (−5,−2), (5,−2): area 32.075 m² (cut).
**Second route.** Ground over the zero line $8\cdot0.2+9\cdot0.535=6.415$; design under it $3+20+2.66=25.66$; sum 32.075.

**Sources.** Derivation.

## E.9 Accuracy of a surface: density, slope, curvature

**Purpose.** Expected height error of a terrain model, before and after the survey.

**Inputs and outputs.** Point density $n$ (points/m²), $\sigma_z$, slope $\alpha$, radius of curvature $r$; out $\sigma_Z$ of the surface.

**Symbols.** $L$ point spacing, $L\approx1/\sqrt n$; $d_s$ distance to the nearest point.

**Formulas.** *Koppe*: $m_H=\pm(A+B\tan\alpha)$, $m_L=\pm(B+A\cot\alpha)$, $A,B$ found by tests for a class of maps.
*Modern forms* [KAR]:
$$\text{airborne lidar: }\sigma_Z[\mathrm{cm}]=\pm\Big(\frac6{\sqrt n}+30\tan\alpha\Big);\qquad\text{photogrammetry: }\sigma_Z=\pm\Big(0.15\,\text{‰}\,h+\frac{0.15}{c[\mathrm{mm}]}\,h\tan\alpha\Big)$$
*From the data* [KRA]: points $k$ in a surrounding area $A_s$ that is flat within the tolerance: $\sigma_{Z}=\mathrm{RMS}/\sqrt{k}$, $k=nA_s$, RMS of the points against the surface. In gaps: $\delta Z\approx d_s^2/(2r)$; unusable when $d_s$ comes near $r$ (they suggest a limit of about $0.5\,r$).
*Triangulated ground*, largest height between chord and surface: curved in one direction $L^2/(8r)$; curved equally in both, equilateral triangle $L^2/(6r)$. Needed spacing for a tolerance $\delta$: $L\le\sqrt{8r\delta}$.
*All together*: $\sigma^2=\sigma_z^2\sum\lambda^2+\tan^2\alpha\,\sigma_{XY}^2+\delta Z^2+\sigma_{\text{common}}^2$.

**Constants.** 6 cm, 30 cm, 0.15 ‰, 0.15 mm: empirical, of the instruments of 2000 to 2006.

**Accuracy and limits.** The numbers do not hold for drone lidar or modern cameras; the form does: take the constants from own check points at two different slopes. Breaklines missing: the error at a kerb is up to its height whatever the density.

**Numerical care.** Copying text from the PDF of [KAR] or [KRA] loses the root signs and the ‰. The formulas here were read from the page image of [KAR], p. 11 of the volume: it prints $0.15\,‰\,h$ and $6/\sqrt n$.

**Example (derived).** $n=4$, $\alpha=0$: 3.0 cm; $\tan\alpha=0.5$: 18.0 cm; $n=1$, $\tan\alpha=0.2$: 12.0 cm. Koppe with $A=1$ m, $B=3$ m (1:10000, [KOP]): $\tan\alpha=0.1$: $m_H=1.3$ m, $m_L=13$ m. $L=5$ m, $r=200$ m: 15.6 mm and 20.8 mm.
**Second route.** $m_L=m_H/\tan\alpha=1.3/0.1=13$. Circle: $200-\sqrt{200^2-2.5^2}=0.015626$ m.

**Sources.** [KOP]; [KAR] equations 1, 2; [KRA] equations 1–3, appendix B; chords: derivation.

---

# F. Feature extraction, in outline

What is established is written as a procedure. What is research is named, with its source; no accuracy is claimed for it here.

## F.1 Edges and straight lines in images and clouds

**Purpose.** Position of an edge below one pixel; best line through edge points.

**Inputs and outputs.** Grey values or points $(x_i,y_i)$. Out: gradient, edge position, line with residuals.

**Symbols.** $\alpha_l$ direction of the line; $\nu$ its normal.

**Formulas.** *Gradient* (weights 1, 2, 1 as in E.6): $g_x,g_y$, size $\sqrt{g_x^2+g_y^2}$, direction $\operatorname{atan2}(g_y,g_x)$. An edge pixel has the largest size along its own direction.
*Below one pixel*: sizes $m_-,m_0,m_+$ along that direction: $\Delta=\dfrac{m_--m_+}{2(m_--2m_0+m_+)}$.
*Line, residuals at right angles*: reduce to the centroid; $s_{xx}=\sum\bar x^2$, $s_{yy}$, $s_{xy}$;
$$\alpha_l=\tfrac12\operatorname{atan2}(2s_{xy},\,s_{xx}-s_{yy}),\quad\boldsymbol\nu=(-\sin\alpha_l,\cos\alpha_l),\quad v_i=\boldsymbol\nu\cdot\bar{\mathbf x}_i,\quad\hat\sigma_0^2=\frac{\sum v^2}{n-2}$$
$\sigma_{\alpha}\approx\hat\sigma_0/\sqrt{s_{ll}}$ with $s_{ll}$ = sum of squares along the line. Corner = intersection of two such lines (`04-cogo.md`).
*Segment detector* [LSD], outline: reduce the image to 80 %; gradient on 2 × 2 pixels; drop small gradients; grow regions of pixels whose direction agrees within 22.5°, starting at the largest gradient; fit a rectangle; accept it when the expected number of such rectangles by chance in the image, $\mathrm{NFA}=(NM)^{5/2}\,\varkappa\,B(n,k,p)$, is at most 1 ($n$ pixels in the rectangle, $k$ with the right direction, $p$ precision, $\varkappa$ number of precisions tried, $B$ tail of the binomial distribution).

**Constants.** 0.8; 22.5°; 1.

**Accuracy and limits.** Established. In 3D: edge = intersection of two fitted planes (D.8), far better than the points at the edge itself, because the beam mixes both sides there.

**Numerical care.** Remove distortion (A.8) before fitting long lines.

**Example (derived).** Points (0,0.02), (1,0.49), (2,1.03), (3,1.51), (4,1.98): centroid (2,1.006), $s_{xx}=10$, $s_{yy}=2.44172$, $s_{xy}=4.94$; $\alpha_l=26.291859°$; $v=1.89,-19.68,21.52,8.92,-12.65$ mm (unit m); $\hat\sigma_0=19.09$ mm. Gradient sizes 12, 40, 30: $\Delta=+0.2368$ pixel.
**Second route.** Smallest singular value of the reduced points divided by $\sqrt3$: 19.09 mm.

**Sources.** [LSD] sections 2, 4 and 5; line: derivation, same as D.8 in the plane.

## F.2 RANSAC

**Purpose.** Model from data with many outliers: planes in clouds, relative orientation (B.5), resection (B.1).

**Inputs and outputs.** Data, minimal solver for $s$ data, tolerance $t$, confidence $z$. Out: model, inliers.

**Symbols.** $w$ share of inliers.

**Formulas.** Repeat $k$ times: draw $s$ data at random; solve; count data with error below $t$. Keep the model with the largest count (or the smallest $\sum\min(e^2,t^2)$). Then least squares with all inliers, new inliers, once more.
$$k=\frac{\log(1-z)}{\log(1-w^s)},\qquad E(k)=w^{-s},\qquad SD(k)=\frac{\sqrt{1-w^s}}{w^s}$$
$w$ unknown: start with $k=\infty$, compute it anew from the best count. $t$: $\sigma\sqrt{\chi^2_{0.95;m}}$, that is $1.96\,\sigma$ for a distance ($m=1$) and $2.45\,\sigma$ for an image point ($m=2$).
Several planes: find the largest, remove its points, repeat; demand that the points of a plane hang together and that their normals agree.

**Constants.** $\sqrt{3.841}=1.960$, $\sqrt{5.991}=2.448$.

**Accuracy and limits.** Established. Draws with noise need more than $k$. A dominant plane misleads the fundamental matrix (B.4).

**Numerical care.** Fixed seed for repeatable results. Reject degenerate draws (points on a line) before solving.

**Example (published) [RAN].** $w=0.5$, $s=4$, $z=0.90$: $k=\log0.1/\log(15/16)=35.7$. Recomputed: 35.68.
**Example (derived).** $z=0.99$: line, $w=0.5$: 17; plane, $w=0.5$: 35; five-point, $w=0.6$: 57; eight-point, $w=0.5$: 1177.
**Second route.** Line: $1-0.75^{17}=0.9925$, one draw less gives 0.98998, below 0.99.

**Sources.** [RAN] section II; tolerance: `03-adjustment.md` A.3.

## F.3 Building footprints

**Purpose.** Outline of a building from a cloud or an orthophoto.

**Inputs and outputs.** nDSM (C.4), points, image; out polygon.

**Symbols.** None.

**Formulas.** Established steps: (1) mask: nDSM above about 2 m and planar (small residual of D.8 in the neighbourhood) or not green in the image; (2) connected areas above a minimum size; (3) outline of the mask or alpha shape of the points; (4) fewer vertices (Douglas-Peucker with a tolerance of about two point spacings); (5) main direction = longest edges, or the rectangle of smallest area, which has one side on an edge of the convex hull; (6) least squares: lines $\boldsymbol\nu\cdot\mathbf x=d$ through the points of each side with conditions parallel or at right angles to the main direction, one unknown $\alpha_l$, one $d$ per side; corners by intersection.
Precision of a side from $n$ edge points at spacing $L$: the last hit lies on average $L/2$ inside the edge: add $L/2$; remaining scatter $L/\sqrt{12n}$.

**Constants.** None that are not tuned.

**Accuracy and limits.** The outline is the **roof edge**, not the wall: eaves of 0.3 to 1 m. It is no substitute for a survey of the wall.

| Study | Method | Reference | Position error |
|---|---|---|---|
| [RSB] table 1, p. 296 | automatic outline, airborne lidar 4 to 7 points/m² and images, Vaihingen, 3 areas | roof outlines by manual stereo plotting, corners good to 10 cm (p. 294) | RMS 0.52 to 1.18 m |
| same | same, Toronto, 6 points/m² | same kind | RMS 1.42 and 1.55 m |
| [RSB] p. 297 | roof planes, area 1: with manual measurement, and automatic | same | RMS 0.66 m, and 0.75 to 0.94 m |
| [KER] p. 172 | corners picked **by hand** in a drone cloud, GSD 11 to 14 mm, nadir and oblique, 40 to 50 m high | 32 points by total station | mean 1.4 cm; 87.5 % within 5 cm |
| [MIR] results | drone, GSD 1.3 cm, 15 check points | GNSS RTK | $\mathrm{RMSE}_H$ 1.94 cm, $\mathrm{RMSE}_V$ 1.52 cm; lengths between building corners against a total station 1.7 cm |

The RMS of [RSB] is taken from outline points to the nearest reference line and leaves out distances over 3 m, so it flatters. Its authors put it at 1 to 2 times the point spacing (p. 296).

**Good enough for a plat?** *Automatic outline: no.* An error of 0.5 to 1.5 m decides no setback and no encroachment. It serves as a first sketch and to find buildings that the crew missed. *Corners measured by a person in a dense drone cloud with oblique images: near it, with check points.* The 1.94 cm of [MIR] is about 3.4 cm at 95 % (factor 1.7308, B.15); the 2 cm + 50 ppm of ALTA/NSPS is a 95 % value for boundary corners, not for buildings, and would not be met. One corner in eight of [KER] missed 5 cm. So: usable to show where a building lies; where a setback, an encroachment or a dimension depends on it, measure the wall on the ground. ALTA/NSPS table A item 7 asks for the building **at ground level** (`docs/research/01-land-surveying.md`), which a roof outline is not. Mark each side in the drawing as measured or as taken from a cloud. The verdict is this document's own reading of the numbers, not a statement of the studies.

Research: outlines directly from networks, trained on images or clouds ([ZOR] polygons from image masks; [P3D] clouds and images together). Their results depend on the training area; use as a proposal that a person checks.

**Numerical care.** Force right angles only where the residuals allow it (test F.1 of `03-adjustment.md`).

**Example (derived).** Points (0,0), (10.02,3.61), (6.79,12.93), (−3.20,9.40): smallest rectangle by its side (−3.20,9.40)–(6.79,12.93): direction 19.461° from the X axis, 10.710 × 9.929 m, 106.34 m². Spacing $L=0.2$ m, $n=50$: shift 0.10 m, scatter 8 mm.
**Second route.** $\operatorname{atan2}(3.53,9.99)=19.461°$.

**Sources.** Steps: common practice, written from the definitions, no text read for them, see "Not confirmed". Accuracy: [RSB], [KER], [MIR], pages in the table. Research: [ZOR], [P3D] (abstracts).

## F.4 Kerb lines and breaklines

**Purpose.** Upper and lower edge of a kerb from mobile or drone clouds.

**Inputs and outputs.** Ground points, trajectory or street axis; out two 3D polylines.

**Symbols.** $q$ offset across the street; $h_k$ height of the kerb.

**Formulas.** Established steps for a visible kerb: (1) slices of 0.1 to 0.5 m at right angles to the axis (E.8); (2) in each slice the step: height difference of 5 to 20 cm within about 10 cm of $q$, slope of the face above 45°; largest response of the derivative of a Gaussian filter; (3) line on the road $z=a_1+b_1q$ and on the pavement $z=a_2+b_2q$ by F.1 without the points of the step; face at $q_k$ = median of its points; lower edge $(q_k,a_1+b_1q_k)$, upper edge $(q_k,a_2+b_2q_k)$; (4) join the slices, robust line or curve fit along the street, gaps where cars stand; (5) lowered kerbs: accept a smaller step only between two confirmed parts.

**Constants.** Limits depend on the country's kerbs.

**Accuracy and limits.** [IBR] use the chain ground, morphology, derivative of a Gaussian, closing of the line, and report a precision of 95 % and 96.5 % for the street floor in two data sets (table 2, p. 198); that is detection, not accuracy of position. Images from above round the edge by one or two pixels (C.1). Lane marks, wires, trees, signs by learned classification: research and products, no confirmed accuracy found here.

| Study | Data | Reference | Position error |
|---|---|---|---|
| [VZ] PDF p. 5 | airborne lidar, 20 points/m² | 200 points on the kerb by GNSS | RMS 0.18 m; **0.08 m** where the kerb is straight; largest 0.55 m; most below 0.10 m |
| [VZ] table 2 | same, thinned to 10 and 5 points/m² | same | RMS 0.25 and 0.33 m |
| [IBR] table 1, p. 197 | mobile lidar, point spacing 7 and 4 cm on the street | kerb drawn by hand **in the same cloud** | mean 5.3 and 6 cm, largest 13 and 21 cm |

[VZ] found 50 to 86 % of the kerb length, the rest hidden by parked cars or lowered. Its larger errors come from the curve fit, which rounds off corners: fit straight parts and arcs separately. The reference of [IBR] shares every error of the trajectory with the result, so its numbers hold for the extraction only; add the accuracy of the cloud (D.2). Its standard deviations (8.9 and 10 cm) are not repeated in the table, because they cannot be right: values between 0 and $M$ with mean $m$ have at most $\sqrt{m(M-m)}=6.4$ and 9.5 cm.

**Good enough for a plat?** *As a boundary or to fix a right of way: no.* The best value, 0.08 m on straight kerbs, is about 0.16 m at 95 % (one direction, factor 1.96). *To show the kerb as a feature of a topographic map:* yes for straight, visible kerbs, after a check against points measured on the ground; not at corners, lowered kerbs and behind parked cars. *For kerb heights in road design: not shown by these studies*, none of them tests the height. Where a dimension from the kerb is printed, measure the kerb. The verdict is this document's own reading.

**Numerical care.** In a DTM keep upper and lower edge as two breaklines a few millimetres apart (E.1).

**Example (derived).** Road $z=100.00-0.02q$, pavement $z=100.05+0.02q$ (points for $q>3.0$), face at $q_k=3.00$: lower edge 99.940, upper 100.110, $h_k=0.170$ m.
**Second route.** $0.05+0.04\cdot3=0.170$.

**Sources.** [IBR] pages 193 to 198; [VZ] sections 2 and 3; fit: derivation.

---

# Not confirmed

Things that a reader must not take as sourced.

1. **D. Brown's papers** (1966, 1971) on lens distortion were not readable (the journal archive on asprs.org has other years, for these two the address answers "not found"; two searches found no other free copy); A.8 rests on later texts and source code. How distortion changes with the focus distance is not treated.
2. **Pix4D**: axis signs of the fisheye model; sign of the tangential term $T_2$ against OpenCV ($p_1=T_1$, $p_2=-T_2$) is derived, not tested on real data.
3. **Metashape**: the angle conventions come from a community manual only.
4. **Rolling shutter** (A.10): the paper of Vautherin and others was read in parts only; some table columns were damaged.
5. **A.12**: working values of $\sigma_x$ are experience values, not from a standard.
6. **P3P** (B.1): two misprints of the paper are corrected here by derivation.
7. **B.4**: the Sampson error is known from the literature; no source was opened.
8. **B.5**: Nistér's paper of 2004 was not opened (the copy at the University of Minnesota did not answer, twice; IEEE sells it); the outline comes from [MAR] and derivation.
9. **B.10**: "doming" and its cure by oblique images: shown by own simulation of one block. Confirmed in kind and size by [JR]; the exact numbers of the table are of that one block.
10. **B.14**: the study [SAN] was readable as abstract only: its numbers of points per area or image are missing (the publisher refuses scripts; the free copy in the Loughborough repository, 7.5 MB, CC BY 4.0, answered "403 Forbidden" to a script on 2026-12-24; a person can open it in a browser: [record](https://dspace.lboro.ac.uk/2134/35995)). A further study (Bondar and Medvedskyi 2024, "at least eight points") is not used: only its abstract was read, and its list of references has entries with placeholder names ("Smith, J., & Doe, A."). The rule "at least five" is derived.
11. **B.7, B.10, D.3**: the examples are simulations with random numbers: right in size, not repeatable to the last digit from the text alone. Each of these entries now has an exact test beside it that is.
12. **C.1**: the accuracy of 0.2 to 1 pixel is an experience value.
13. **D.2**: apparent error of the printed table B.8 of [ASPRS]: at 5000 m it has 42.0 cm, its own formula gives 42.2 cm.
14. **D.3**: the paper by Skaloud and Lichti (2006) was not readable (the EPFL server asks for a human); its method was read in [SKA].
15. **D.4**: signs of the axis errors follow [LI9]; makers may use others.
16. **D.6**: limits for rejecting pairs are usual choices. [BMK] was read in a course copy, p. 243 only.
17. **D.9, cloth simulation**: witness is library source code only. The paper (Remote Sensing 8, 501) is open access, but mdpi.com refuses scripts and a search found no other copy.
18. **D.10**: LAS and E57 are taken from the formats document of this project, not read again.
19. **E.1**: the order of flips for a constraint is derived; the method by deleting and filling is from [SHB].
20. **E.9**: the constants of the modern forms are of 2000 to 2006 and were not tested on newer instruments.
21. **F.3, F.4**: the steps and limits are common practice. The accuracies come from few sites; the verdicts on plats are this document's own. No study was found that tests kerb heights, or kerbs from mobile lidar against ground points, except L. Zhou and G. Vosselman (2012, International Journal of Applied Earth Observation and Geoinformation): 0.11 m airborne and 0.06 m mobile against GPS points, seen only in a search result, paper and abstract page not opened.
22. **Copies not from the issuer**: [TRI] (Johns Hopkins), [GLE] (OpenTopography), [ASPRS] (cnig.gouv.fr), [BMK] (Stanford). They were not compared with the originals.
