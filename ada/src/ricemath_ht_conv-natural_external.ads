--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ricemath_Ht_Conv.Uncertain;

generic
   with package Numbers is new Numerics (<>);
package Ricemath_Ht_Conv.Natural_External with
    SPARK_Mode => Off  --  Correlations use float arithmetic.
is
   use Numbers;
   --  Mean Nusselt number Nu=hL/k, Ra and Pr dimensionless. Invalid_Input:
   --  Ra >=0, Pr >0. No_Value: no finite Nu above 0. psi=(1+(a/Pr)^(9/16))^e.
   --  Plate: Nu=(0.825+0.387 Ra^(1/6)/psi(0.492,8/27))^2; flag Ra<=1e12.
   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=0.68+0.670 Ra^(1/4)/psi(0.492,4/9); flag "ra" above 1e9.
   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=(0.60+0.387 Ra^(1/6)/psi(0.559,8/27))^2; flag "ra" above 1e12.
   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;
   --  Nu=2+0.589 Ra^(1/4)/psi(0.469,4/9); flags: Ra<=1e11, Pr>=0.7.
   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;

   --  Mixed convection: Nu^n = Nu_f^n + Nu_n^n (assisting) or the opposing
   --  form. Invalid_Input: Nu_f >=0, Nu_n >=0, n >0. No_Value: opposing flow
   --  with no positive result. Flag "exponent" outside 3 to 4.
   function Mixed_Convection_Nusselt
     (Nu_Forced, Nu_Natural, Exponent : Real_Type; Assisting : Boolean)
      return Estimate_Result;

   --  Richardson number Ri = Gr/Re^2. Invalid_Input: Gr >=0, Re >0.
   --  Flag "ri" outside 0.1 to 10.
   function Richardson_Number (Gr, Re : Real_Type) return Estimate_Result;

   --  Popiel and Churchill vertical cylinder. Invalid_Input: Ra, Pr, L/D >0
   --  (Ra >=0 checked as the plate form). Flags: "ra" above 1e12, "pr"
   --  outside 0.01 to 100.
   function Popiel_Churchill_Vertical_Cylinder_Nusselt
     (Ra, Pr, L_Over_D : Real_Type) return Estimate_Result;

   --  Kuehn and Goldstein horizontal cylinder. Invalid_Input: Ra >0, Pr >0.
   function Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
     (Ra, Pr : Real_Type) return Estimate_Result;

   --  Overloads for numbers with an uncertainty (see Uncertain): the closed
   --  form gradient. The value has the bits of the plain result.
   package U is new Ricemath_Ht_Conv.Uncertain (Numbers);
   function Churchill_Chu_Vertical_Plate_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Chu_Vertical_Plate_Laminar_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Chu_Horizontal_Cylinder_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
   function Churchill_Sphere_Natural_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;

   --  Mixed convection with uncertain inputs. Gradients are analytic:
   --  with s = +1 (assisting) or -1 and P = (Nu_n/Nu_f)^n, the value is
   --  Nu_f (1+sP)^(1/n); when Nu_f = 0 the value is Nu_n.
   function Mixed_Convection_Nusselt
     (Nu_Forced, Nu_Natural, Exponent : U.Measured;
      Assisting                       : Boolean;
      Corr                            : U.Correlation := U.No_Correlation)
      return U.Result;

   --  Richardson number with uncertain Gr and Re. Gradients: 1/Re^2 and
   --  -2 Gr/Re^3.
   function Richardson_Number
     (Gr, Re : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;

   --  Popiel and Churchill with uncertain inputs. Gradients are central
   --  differences of the plain function with a relative step of 1.0E-6.
   --  A side that is not a success gives a zero gradient for that input.
   function Popiel_Churchill_Vertical_Cylinder_Nusselt
     (Ra, Pr, L_Over_D : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;

   --  Kuehn and Goldstein with uncertain inputs (central differences, as
   --  for Popiel_Churchill_Vertical_Cylinder_Nusselt).
   function Kuehn_Goldstein_Horizontal_Cylinder_Nusselt
     (Ra, Pr : U.Measured; Corr : U.Correlation := U.No_Correlation)
      return U.Result;
end Ricemath_Ht_Conv.Natural_External;
