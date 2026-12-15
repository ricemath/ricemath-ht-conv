with Ricemath_Ht_Conv.Correlation;

package body Ricemath_Ht_Conv.Cylinder_Sphere is
   subtype Real is Real_Type;
   package Engine is new Correlation (Numbers);
   use Engine;
   function Churchill_Bernstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Bernstein, Re, Pr, One));
   function Zukauskas_Cylinder_Nusselt
     (Re, Pr, Pr_Wall : Real) return Estimate_Result
   is (Evaluate (Zukauskas, Re, Pr, Pr_Wall));
   function Whitaker_Sphere_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is (Evaluate (Whitaker, Re, Pr, Viscosity_Ratio));
   function Fand_Cylinder_Nusselt (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Fand, Re, Pr, One));
   function Perkins_Leppert_Cylinder_Nusselt
     (Re, Pr, Viscosity_Ratio : Real) return Estimate_Result
   is (Evaluate (Perkins, Re, Pr, Viscosity_Ratio));
   function Sanitjai_Goldstein_Cylinder_Nusselt
     (Re, Pr : Real) return Estimate_Result
   is (Evaluate (Goldstein, Re, Pr, One));
end Ricemath_Ht_Conv.Cylinder_Sphere;
