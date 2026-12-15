with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Cylinder_Sphere is
   package Engine is new Correlation (Numbers);
   use Engine;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Cb, Re, Pr, One));
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real_Type) return Estimate_Result
   is (Evaluate (Z, Re, Pr, Pr_Wall));
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Wh, Re, Pr, Viscosity_Ratio));
   function Fand_Cylinder_Nusselt (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Fa, Re, Pr, One));
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real_Type) return Estimate_Result
   is (Evaluate (Pl, Re, Pr, Viscosity_Ratio));
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real_Type) return Estimate_Result
   is (Evaluate (Sg, Re, Pr, One));
end Ricemath_Ht_Conv.Cylinder_Sphere;
