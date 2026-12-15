with Ricemath_Ht_Conv.Checks;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Tube_Bank is
   subtype Real is Real_Type;
   package Chk is new Checks (Numbers);
   package Ops is new Float_Ops (Real);
   use Chk;
   use Ops;
   function C (V : Long_Float) return Real renames From_F64;

   Aligned_Rows   : constant Row_Table :=
     [(1, 0.70),
      (2, 0.80),
      (3, 0.86),
      (4, 0.90),
      (5, 0.92),
      (7, 0.95),
      (10, 0.97),
      (13, 0.98),
      (16, 0.99),
      (20, 1.0)];
   Staggered_Rows : constant Row_Table :=
     [(1, 0.64),
      (2, 0.76),
      (3, 0.84),
      (4, 0.89),
      (5, 0.92),
      (7, 0.95),
      (10, 0.97),
      (13, 0.98),
      (16, 0.99),
      (20, 1.0)];

   function Invalid_Text (Name, Reason : String) return Estimate_Result
   is (Invalid_Input,
       Name'Length,
       Reason'Length,
       Invalid (Name, Reason));

   --  C and m by Re and layout, with strict upper bounds.
   procedure Coefficients
     (Layout     : Tube_Layout;
      Re         : Real;
      St_Over_Sl : Real;
      Coef       : out Real;
      Exponent   : out Long_Float);
   procedure Coefficients
     (Layout     : Tube_Layout;
      Re         : Real;
      St_Over_Sl : Real;
      Coef       : out Real;
      Exponent   : out Long_Float)
   is
      Is_Aligned : constant Boolean := Layout = Aligned;
   begin
      Exponent := 0.40;
      if Re < C (100.0) then
         Coef := C (if Is_Aligned then 0.80 else 0.90);
      elsif Re < C (1000.0) then
         Coef := C (0.51);
         Exponent := 0.50;
      elsif Re < C (2.0E5) then
         Exponent := (if Is_Aligned then 0.63 else 0.60);
         if Is_Aligned then
            Coef := C (0.27);
         elsif St_Over_Sl < C (2.0) then
            Coef := C (0.35) * Powf (St_Over_Sl, C (0.2));
         else
            Coef := C (0.40);
         end if;
      else
         Coef := C (if Is_Aligned then 0.021 else 0.022);
         Exponent := 0.84;
      end if;
   end Coefficients;

   function Zukauskas_Tube_Bank_Nusselt
     (Layout : Tube_Layout; Re, Pr, Pr_Wall, St_Over_Sl : Real_Type)
      return Estimate_Result
   is
      Coef     : Real;
      Exponent : Long_Float;
      Nu       : Real;
   begin
      if Is_Bad (Re, False) then
         return Bad ("re", False);
      elsif Is_Bad (Pr, False) then
         return Bad ("pr", False);
      elsif Is_Bad (Pr_Wall, False) then
         return Bad ("pr_wall", False);
      elsif Is_Bad (St_Over_Sl, False) then
         return Bad ("st_over_sl", False);
      end if;
      Coefficients (Layout, Re, St_Over_Sl, Coef, Exponent);
      Nu :=
        ((Coef * Powf (Re, C (Exponent))) * Powf (Pr, C (0.36)))
        * Sqrt (Sqrt (Pr / Pr_Wall));
      return
        Finish
          (Nu,
           (if Outside (Re, 10.0, 2.0E6)
            then "re"
            elsif Outside (Pr, 0.7, 500.0)
            then "pr"
            elsif Layout = Aligned
              and then Outside (St_Over_Sl, 0.7, Long_Float'Last)
            then "st_over_sl"
            else ""));
   end Zukauskas_Tube_Bank_Nusselt;

   function Row_Factor (Rows : Natural; Table : Row_Table) return Real_Type is
   begin
      if Rows >= 20 then
         return One;
      end if;
      for I in Table'First .. Table'Last - 1 loop
         if Table (I).Rows <= Rows and then Rows < Table (I + 1).Rows then
            declare
               --  Divide before multiplying, as in Rust.
               Step  : constant Real :=
                 C (Long_Float (Rows - Table (I).Rows))
                 / C (Long_Float (Table (I + 1).Rows - Table (I).Rows));
               Start : constant Real := C (Table (I).Factor);
            begin
               return Start + (C (Table (I + 1).Factor) - Start) * Step;
            end;
         end if;
      end loop;
      return One;
   end Row_Factor;

   function Zukauskas_Row_Correction
     (Layout : Tube_Layout; Rows : Natural) return Estimate_Result is
   begin
      if Rows = 0 then
         return Invalid_Text ("rows", "must be at least 1");
      end if;
      return
        Finish
          (Row_Factor
             (Rows,
              (if Layout = Aligned
               then Aligned_Rows
               else Staggered_Rows)),
           "");
   end Zukauskas_Row_Correction;

   function Tube_Bank_Max_Velocity_Ratio
     (Layout : Tube_Layout; St_Over_D, Sl_Over_D : Real_Type)
      return Estimate_Result
   is
      Half_T, Diagonal, Transverse_Gap, Diagonal_Gap : Real;
   begin
      if not (Is_Finite (St_Over_D) and then St_Over_D > One) then
         return
           Invalid_Text ("st_over_d", "must be finite and greater than 1");
      elsif Is_Bad (Sl_Over_D, False) then
         return Bad ("sl_over_d", False);
      elsif Layout = Aligned then
         return Finish (St_Over_D / (St_Over_D - One), "");
      end if;
      Half_T := St_Over_D * C (0.5);
      Diagonal := Sqrt (Sl_Over_D * Sl_Over_D + Half_T * Half_T);
      if not (Diagonal > One) then
         return
           Invalid_Text
             ("sl_over_d",
              "the diagonal pitch must be greater than the tube diameter");
      end if;
      Transverse_Gap := St_Over_D - One;
      Diagonal_Gap := C (2.0) * (Diagonal - One);
      return
        Finish
          (St_Over_D
           / (if Diagonal_Gap < Transverse_Gap
              then Diagonal_Gap
              else Transverse_Gap),
           "");
   end Tube_Bank_Max_Velocity_Ratio;
end Ricemath_Ht_Conv.Tube_Bank;
