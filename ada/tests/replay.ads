--  The replay helper: the comparison rules of the Rust replay.
--  Error rows: the error kind and the name must match. Route O:
--  |y - o| <= k * eps * scale. Range column: "in" gives no name, other
--  text must be the name. Route X: |y - x| <= bound + |x - o|. Route P
--  (mono = up): a step down is at most twice the larger adjacent bound,
--  grouped by variant and a2 .. a5.

with Fixture_Reader;
with Ricemath_Ht_Conv;

generic
   with package Numbers is new Ricemath_Ht_Conv.Numerics (<>);
   type Args is array (Positive range <>) of Numbers.Real_Type;
   with function F
     (Variant : String; A : Args) return Numbers.Estimate_Result;
procedure Replay
  (Item     : Fixture_Reader.Table;
   Name     : String;
   Result   : out Fixture_Reader.Report;
   Failures : in out Fixture_Reader.Field_Vectors.Vector);
