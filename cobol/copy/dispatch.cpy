           EVALUATE TRUE
             WHEN WS-PREC = "f64" AND WS-NAME = "dittus_boelter_nusselt"
               MOVE ARG-D(3) TO I32-ARG(3)
               CALL "rm_htconv_dittus_boelter_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE I32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "dittus_boelter_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO I32-ARG(3)
               CALL "rm_htconv_dittus_boelter_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE I32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "gnielinski_nusselt"
               CALL "rm_htconv_gnielinski_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "gnielinski_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_gnielinski_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "petukhov_friction_factor"
               CALL "rm_htconv_petukhov_friction_factor"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "petukhov_friction_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_petukhov_friction_factor_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "sieder_tate_turbulent_nusselt"
               CALL "rm_htconv_sieder_tate_turbulent_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "sieder_tate_turbulent_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_sieder_tate_turbulent_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "colburn_nusselt"
               CALL "rm_htconv_colburn_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "colburn_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_colburn_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "petukhov_nusselt"
               CALL "rm_htconv_petukhov_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "petukhov_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_petukhov_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "hausen_nusselt"
               CALL "rm_htconv_hausen_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "hausen_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_hausen_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "sieder_tate_laminar_nusselt"
               CALL "rm_htconv_sieder_tate_laminar_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3) BY VALUE ARG-D(4)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "sieder_tate_laminar_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               MOVE ARG-D(4) TO F32-ARG(4)
               CALL "rm_htconv_sieder_tate_laminar_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3) BY VALUE F32-ARG(4)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_laminar_local_nusselt"
               CALL "rm_htconv_flat_plate_laminar_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_laminar_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_flat_plate_laminar_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_laminar_average_nusselt"
               CALL "rm_htconv_flat_plate_laminar_average_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_laminar_average_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_flat_plate_laminar_average_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_turbulent_local_nusselt"
               CALL "rm_htconv_flat_plate_turbulent_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_turbulent_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_flat_plate_turbulent_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_mixed_average_nusselt"
               CALL "rm_htconv_flat_plate_mixed_average_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_mixed_average_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_flat_plate_mixed_average_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_ozoe_flat_plate_local_nusselt"
               CALL "rm_htconv_churchill_ozoe_flat_plate_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_ozoe_flat_plate_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_ozoe_flat_plate_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_bernstein_cylinder_nusselt"
               CALL "rm_htconv_churchill_bernstein_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_bernstein_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_bernstein_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "zukauskas_cylinder_nusselt"
               CALL "rm_htconv_zukauskas_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "zukauskas_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_zukauskas_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "whitaker_sphere_nusselt"
               CALL "rm_htconv_whitaker_sphere_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "whitaker_sphere_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_whitaker_sphere_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_chu_vertical_plate_nusselt"
               CALL "rm_htconv_churchill_chu_vertical_plate_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_chu_vertical_plate_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_chu_vertical_plate_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_chu_vertical_plate_laminar_nusselt"
               CALL "rm_htconv_churchill_chu_vertical_plate_laminar_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_chu_vertical_plate_laminar_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_chu_vertical_plate_laminar_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_chu_horizontal_cylinder_nusselt"
               CALL "rm_htconv_churchill_chu_horizontal_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_chu_horizontal_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_chu_horizontal_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_sphere_natural_nusselt"
               CALL "rm_htconv_churchill_sphere_natural_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_sphere_natural_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_sphere_natural_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "horizontal_plate_upper_hot_nusselt"
               CALL "rm_htconv_horizontal_plate_upper_hot_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "horizontal_plate_upper_hot_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_horizontal_plate_upper_hot_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "horizontal_plate_lower_hot_nusselt"
               CALL "rm_htconv_horizontal_plate_lower_hot_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "horizontal_plate_lower_hot_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_horizontal_plate_lower_hot_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "hollands_horizontal_enclosure_nusselt"
               CALL "rm_htconv_hollands_horizontal_enclosure_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "hollands_horizontal_enclosure_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_hollands_horizontal_enclosure_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "globe_dropkin_horizontal_enclosure_nusselt"
               CALL "rm_htconv_globe_dropkin_horizontal_enclosure_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "globe_dropkin_horizontal_enclosure_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_globe_dropkin_horizontal_enclosure_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "catton_vertical_enclosure_nusselt"
               CALL "rm_htconv_catton_vertical_enclosure_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "catton_vertical_enclosure_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_catton_vertical_enclosure_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "macgregor_emery_vertical_enclosure_nusselt"
               CALL "rm_htconv_macgregor_emery_vertical_enclosure_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "macgregor_emery_vertical_enclosure_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_macgregor_emery_vertical_enclosure_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "concentric_cylinders_conductivity_ratio"
               CALL "rm_htconv_concentric_cylinders_conductivity_ratio"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "concentric_cylinders_conductivity_ratio"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_concentric_cylinders_conductivity_ratio_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "concentric_spheres_conductivity_ratio"
               CALL "rm_htconv_concentric_spheres_conductivity_ratio"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "concentric_spheres_conductivity_ratio"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_concentric_spheres_conductivity_ratio_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "zukauskas_tube_bank_nusselt"
               MOVE ARG-D(1) TO I32-ARG(1)
               CALL "rm_htconv_zukauskas_tube_bank_nusselt"
                   USING BY VALUE I32-ARG(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3) BY VALUE ARG-D(4) BY VALUE ARG-D(5)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "zukauskas_tube_bank_nusselt"
               MOVE ARG-D(1) TO I32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               MOVE ARG-D(4) TO F32-ARG(4)
               MOVE ARG-D(5) TO F32-ARG(5)
               CALL "rm_htconv_zukauskas_tube_bank_nusselt_f32"
                   USING BY VALUE I32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3) BY VALUE F32-ARG(4) BY VALUE F32-ARG(5)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "zukauskas_row_correction"
               MOVE ARG-D(1) TO I32-ARG(1)
               MOVE ARG-D(2) TO U32-ARG(2)
               CALL "rm_htconv_zukauskas_row_correction"
                   USING BY VALUE I32-ARG(1) BY VALUE U32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "zukauskas_row_correction"
               MOVE ARG-D(1) TO I32-ARG(1)
               MOVE ARG-D(2) TO U32-ARG(2)
               CALL "rm_htconv_zukauskas_row_correction_f32"
                   USING BY VALUE I32-ARG(1) BY VALUE U32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "tube_bank_max_velocity_ratio"
               MOVE ARG-D(1) TO I32-ARG(1)
               CALL "rm_htconv_tube_bank_max_velocity_ratio"
                   USING BY VALUE I32-ARG(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "tube_bank_max_velocity_ratio"
               MOVE ARG-D(1) TO I32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_tube_bank_max_velocity_ratio_f32"
                   USING BY VALUE I32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "fand_cylinder_nusselt"
               CALL "rm_htconv_fand_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "fand_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_fand_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "perkins_leppert_cylinder_nusselt"
               CALL "rm_htconv_perkins_leppert_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "perkins_leppert_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_perkins_leppert_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "sanitjai_goldstein_cylinder_nusselt"
               CALL "rm_htconv_sanitjai_goldstein_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "sanitjai_goldstein_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_sanitjai_goldstein_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_laminar_heat_flux_local_nusselt"
               CALL "rm_htconv_flat_plate_laminar_heat_flux_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_laminar_heat_flux_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_flat_plate_laminar_heat_flux_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "flat_plate_turbulent_heat_flux_local_nusselt"
               CALL "rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "flat_plate_turbulent_heat_flux_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_flat_plate_turbulent_heat_flux_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "churchill_ozoe_heat_flux_local_nusselt"
               CALL "rm_htconv_churchill_ozoe_heat_flux_local_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "churchill_ozoe_heat_flux_local_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_churchill_ozoe_heat_flux_local_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "unheated_start_laminar_factor"
               CALL "rm_htconv_unheated_start_laminar_factor"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "unheated_start_laminar_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_unheated_start_laminar_factor_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "unheated_start_turbulent_factor"
               CALL "rm_htconv_unheated_start_turbulent_factor"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "unheated_start_turbulent_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_unheated_start_turbulent_factor_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "seban_shimazaki_nusselt"
               CALL "rm_htconv_seban_shimazaki_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "seban_shimazaki_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_seban_shimazaki_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "skupinski_nusselt"
               CALL "rm_htconv_skupinski_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "skupinski_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_skupinski_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "lyon_nusselt"
               CALL "rm_htconv_lyon_nusselt"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "lyon_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_lyon_nusselt_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "vdi_laminar_mean_nusselt_t"
               CALL "rm_htconv_vdi_laminar_mean_nusselt_t"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "vdi_laminar_mean_nusselt_t"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_vdi_laminar_mean_nusselt_t_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "shah_entry_mean_nusselt_t"
               CALL "rm_htconv_shah_entry_mean_nusselt_t"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "shah_entry_mean_nusselt_t"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_shah_entry_mean_nusselt_t_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "shah_london_rectangular_nusselt_t"
               CALL "rm_htconv_shah_london_rectangular_nusselt_t"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "shah_london_rectangular_nusselt_t"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_shah_london_rectangular_nusselt_t_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "shah_london_rectangular_nusselt_h1"
               CALL "rm_htconv_shah_london_rectangular_nusselt_h1"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "shah_london_rectangular_nusselt_h1"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_shah_london_rectangular_nusselt_h1_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "rectangular_hydraulic_diameter"
               CALL "rm_htconv_rectangular_hydraulic_diameter"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "rectangular_hydraulic_diameter"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_rectangular_hydraulic_diameter_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "haaland_friction_factor"
               CALL "rm_htconv_haaland_friction_factor"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "haaland_friction_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_haaland_friction_factor_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "swamee_jain_friction_factor"
               CALL "rm_htconv_swamee_jain_friction_factor"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "swamee_jain_friction_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_swamee_jain_friction_factor_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "colebrook_friction_factor"
               CALL "rm_htconv_colebrook_friction_factor"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "colebrook_friction_factor"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_colebrook_friction_factor_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "mixed_convection_nusselt"
               MOVE ARG-D(4) TO I32-ARG(4)
               CALL "rm_htconv_mixed_convection_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3) BY VALUE I32-ARG(4)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "mixed_convection_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               MOVE ARG-D(4) TO I32-ARG(4)
               CALL "rm_htconv_mixed_convection_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3) BY VALUE I32-ARG(4)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "richardson_number"
               CALL "rm_htconv_richardson_number"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "richardson_number"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_richardson_number_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "popiel_churchill_vertical_cylinder_nusselt"
               CALL "rm_htconv_popiel_churchill_vertical_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "popiel_churchill_vertical_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_popiel_churchill_vertical_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "kuehn_goldstein_horizontal_cylinder_nusselt"
               CALL "rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "kuehn_goldstein_horizontal_cylinder_nusselt"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_kuehn_goldstein_horizontal_cylinder_nusselt_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "straight_fin_efficiency_adiabatic_tip"
               CALL "rm_htconv_straight_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "straight_fin_efficiency_adiabatic_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_straight_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "straight_fin_efficiency_convective_tip"
               CALL "rm_htconv_straight_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "straight_fin_efficiency_convective_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_straight_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "pin_fin_efficiency_adiabatic_tip"
               CALL "rm_htconv_pin_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "pin_fin_efficiency_adiabatic_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               CALL "rm_htconv_pin_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "pin_fin_efficiency_convective_tip"
               CALL "rm_htconv_pin_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "pin_fin_efficiency_convective_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_pin_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "corrected_fin_length"
               CALL "rm_htconv_corrected_fin_length"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "corrected_fin_length"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_corrected_fin_length_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "overall_surface_efficiency"
               CALL "rm_htconv_overall_surface_efficiency"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "overall_surface_efficiency"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_overall_surface_efficiency_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "annular_fin_efficiency_adiabatic_tip"
               CALL "rm_htconv_annular_fin_efficiency_adiabatic_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "annular_fin_efficiency_adiabatic_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               CALL "rm_htconv_annular_fin_efficiency_adiabatic_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f64" AND WS-NAME = "annular_fin_efficiency_convective_tip"
               CALL "rm_htconv_annular_fin_efficiency_convective_tip"
                   USING BY VALUE ARG-D(1) BY VALUE ARG-D(2) BY VALUE ARG-D(3)
                   BY REFERENCE HTCONV-ESTIMATE HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST-VALUE TO WS-WIDE
               MOVE EST-OUT-OF-RANGE TO WS-RANGE
             WHEN WS-PREC = "f32" AND WS-NAME = "annular_fin_efficiency_convective_tip"
               MOVE ARG-D(1) TO F32-ARG(1)
               MOVE ARG-D(2) TO F32-ARG(2)
               MOVE ARG-D(3) TO F32-ARG(3)
               CALL "rm_htconv_annular_fin_efficiency_convective_tip_f32"
                   USING BY VALUE F32-ARG(1) BY VALUE F32-ARG(2) BY VALUE F32-ARG(3)
                   BY REFERENCE HTCONV-ESTIMATE-F32 HTCONV-ERROR-DETAIL
                   RETURNING WS-STATUS
               MOVE EST32-VALUE TO WS-WIDE
               MOVE EST32-OUT-OF-RANGE TO WS-RANGE
             WHEN OTHER
               MOVE 100 TO WS-STATUS
           END-EVALUATE
