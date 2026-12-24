# Worker notes HTCONV-UNCERTAIN-09-JAVA-2
- Plan: generator tools/gen_java_uncertain.py writes the Measured overloads and *Propagate methods (61 C functions) into a marked region of HtConv.java. A hand-written helper calls rm_ht_conv_*_propagate.
- Then: a Java test class, a gate step, a feature file.
- Generator, helper, PropagationTest done and passing; gate step added.
