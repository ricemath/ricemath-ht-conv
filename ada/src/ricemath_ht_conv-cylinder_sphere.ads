--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Cylinder_Sphere with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  All inputs and Nu are dimensionless; re and Nu use the diameter.
   --  Invalid_Input: first nonpositive or nonfinite argument.
   --  No_Value: nonpositive or nonfinite output. Flags keep the first bound.
   --  viscosity_ratio=mu_free_stream/mu_wall; pr_wall is at the wall.

   --  Nu=0.3+0.62 re^0.5 pr^(1/3)/(1+(0.4/pr)^(2/3))^0.25
   --  * (1+(re/282000)^0.625)^0.8. Range re*pr >= 0.2 flags pe.
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu=C re^m pr^n (pr/pr_wall)^0.25; n=0.37 if pr<=10, else 0.36.
   --  (C,m)=(0.75,0.4),(0.51,0.5),(0.26,0.6),(0.076,0.7)
   --  below re=40,1000,2e5,infinity.
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real_Type) return Estimate_Result;
   --  Nu=2+(0.4 re^0.5+0.06 re^(2/3)) pr^0.4 viscosity_ratio^0.25.
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result;
   --  Nu=(0.35+0.34 re^0.5+0.15 re^0.58) pr^0.3; re [0.1,1e5].
   function Fand_Cylinder_Nusselt (Re, Pr : Real_Type) return Estimate_Result;
   --  Nu=(0.31 re^0.5+0.11 re^0.67) pr^0.4 viscosity_ratio^0.25.
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result;
   --  Nu=0.446 re^0.5 pr^0.35+0.528 B^-0.2 pr^0.42,
   --  B=6.5^-5 exp(-re/1000)+(0.031 re^0.8)^-5.
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty (see Uncertain): one Measured
   --  for each input and an optional Correlation. The value has the bits of
   --  the plain result; the plain errors stay. The gradient is the closed
   --  form of each term. Zukauskas joins the forms of a near seam.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : U.Measured;
      Corr            : U.Correlation := U.No_Correlation)
      return U.Result;
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return U.Result;
   function Fand_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : U.Measured;
      Corr                    : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Cylinder_Sphere;
