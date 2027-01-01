# Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

.range_names <- c(
  "re", "pr", "ra", "re_c", "viscosity_ratio", "h_over_l", "st_over_sl", "pe", "gz"
)

.htconv_signature <- list(
  dittus_boelter_nusselt = list(names = c("re", "pr", "heat_flow"), kinds = c("number", "number", "heat_flow")),
  gnielinski_nusselt = list(names = c("re", "pr", "fd"), kinds = c("number", "number", "number")),
  petukhov_friction_factor = list(names = c("re"), kinds = c("number")),
  sieder_tate_turbulent_nusselt = list(names = c("re", "pr", "viscosity_ratio"), kinds = c("number", "number", "number")),
  colburn_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  petukhov_nusselt = list(names = c("re", "pr", "fd"), kinds = c("number", "number", "number")),
  hausen_nusselt = list(names = c("re", "pr", "d_over_l"), kinds = c("number", "number", "number")),
  sieder_tate_laminar_nusselt = list(names = c("re", "pr", "d_over_l", "viscosity_ratio"), kinds = c("number", "number", "number", "number")),
  rohsenow_heat_flux = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "csf", "n", "delta_t"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number", "number", "number")),
  rohsenow_excess_temperature = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "csf", "n", "heat_flux"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number", "number", "number")),
  zuber_critical_heat_flux = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "constant"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number")),
  nusselt_film_thickness = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "x", "delta_t"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number", "number")),
  nusselt_film_local_coefficient = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "x", "delta_t"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number", "number")),
  nusselt_film_condensation_plate = list(names = c("rl", "rv", "ml", "kl", "cpl", "hfg", "st", "g", "length", "delta_t"), kinds = c("number", "number", "number", "number", "number", "number", "number", "number", "number", "number")),
  condensate_flow_per_width = list(names = c("mean_coefficient", "delta_t", "length", "latent_heat"), kinds = c("number", "number", "number", "number")),
  film_reynolds_number = list(names = c("flow", "liquid_viscosity"), kinds = c("number", "number")),
  inclined_plate_gravity = list(names = c("g", "angle"), kinds = c("number", "number")),
  flat_plate_laminar_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  flat_plate_laminar_average_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  flat_plate_turbulent_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  flat_plate_mixed_average_nusselt = list(names = c("re", "pr", "re_c"), kinds = c("number", "number", "number")),
  churchill_ozoe_flat_plate_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  churchill_bernstein_cylinder_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  zukauskas_cylinder_nusselt = list(names = c("re", "pr", "pr_wall"), kinds = c("number", "number", "number")),
  whitaker_sphere_nusselt = list(names = c("re", "pr", "viscosity_ratio"), kinds = c("number", "number", "number")),
  churchill_chu_vertical_plate_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  churchill_chu_vertical_plate_laminar_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  churchill_chu_horizontal_cylinder_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  churchill_sphere_natural_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  horizontal_plate_upper_hot_nusselt = list(names = c("ra"), kinds = c("number")),
  horizontal_plate_lower_hot_nusselt = list(names = c("ra"), kinds = c("number")),
  hollands_horizontal_enclosure_nusselt = list(names = c("ra"), kinds = c("number")),
  globe_dropkin_horizontal_enclosure_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  catton_vertical_enclosure_nusselt = list(names = c("ra", "pr", "h_over_l"), kinds = c("number", "number", "number")),
  macgregor_emery_vertical_enclosure_nusselt = list(names = c("ra", "pr", "h_over_l"), kinds = c("number", "number", "number")),
  concentric_cylinders_conductivity_ratio = list(names = c("ra", "pr", "diameter_ratio"), kinds = c("number", "number", "number")),
  concentric_spheres_conductivity_ratio = list(names = c("ra", "pr", "diameter_ratio"), kinds = c("number", "number", "number")),
  zukauskas_tube_bank_nusselt = list(names = c("layout", "re", "pr", "pr_wall", "st_over_sl"), kinds = c("layout", "number", "number", "number", "number")),
  zukauskas_row_correction = list(names = c("layout", "rows"), kinds = c("layout", "rows")),
  tube_bank_max_velocity_ratio = list(names = c("layout", "st_over_d", "sl_over_d"), kinds = c("layout", "number", "number")),
  fand_cylinder_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  perkins_leppert_cylinder_nusselt = list(names = c("re", "pr", "viscosity_ratio"), kinds = c("number", "number", "number")),
  sanitjai_goldstein_cylinder_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  flat_plate_laminar_heat_flux_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  flat_plate_turbulent_heat_flux_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  churchill_ozoe_heat_flux_local_nusselt = list(names = c("re", "pr"), kinds = c("number", "number")),
  unheated_start_laminar_factor = list(names = c("xi_over_x"), kinds = c("number")),
  unheated_start_turbulent_factor = list(names = c("xi_over_x"), kinds = c("number")),
  seban_shimazaki_nusselt = list(names = c("pe"), kinds = c("number")),
  skupinski_nusselt = list(names = c("pe"), kinds = c("number")),
  lyon_nusselt = list(names = c("pe"), kinds = c("number")),
  vdi_laminar_mean_nusselt_t = list(names = c("re", "pr", "d_over_l"), kinds = c("number", "number", "number")),
  shah_entry_mean_nusselt_t = list(names = c("re", "pr", "d_over_l"), kinds = c("number", "number", "number")),
  shah_london_rectangular_nusselt_t = list(names = c("aspect"), kinds = c("number")),
  shah_london_rectangular_nusselt_h1 = list(names = c("aspect"), kinds = c("number")),
  rectangular_hydraulic_diameter = list(names = c("width", "height"), kinds = c("number", "number")),
  haaland_friction_factor = list(names = c("re", "rel_roughness"), kinds = c("number", "number")),
  swamee_jain_friction_factor = list(names = c("re", "rel_roughness"), kinds = c("number", "number")),
  colebrook_friction_factor = list(names = c("re", "rel_roughness"), kinds = c("number", "number")),
  mixed_convection_nusselt = list(names = c("nu_forced", "nu_natural", "exponent", "assisting"), kinds = c("number", "number", "number", "assisting")),
  richardson_number = list(names = c("gr", "re"), kinds = c("number", "number")),
  popiel_churchill_vertical_cylinder_nusselt = list(names = c("ra", "pr", "l_over_d"), kinds = c("number", "number", "number")),
  kuehn_goldstein_horizontal_cylinder_nusselt = list(names = c("ra", "pr"), kinds = c("number", "number")),
  straight_fin_efficiency_adiabatic_tip = list(names = c("ml"), kinds = c("number")),
  straight_fin_efficiency_convective_tip = list(names = c("ml", "tip_parameter"), kinds = c("number", "number")),
  pin_fin_efficiency_adiabatic_tip = list(names = c("ml"), kinds = c("number")),
  pin_fin_efficiency_convective_tip = list(names = c("ml", "tip_parameter"), kinds = c("number", "number")),
  corrected_fin_length = list(names = c("length", "area_over_perimeter"), kinds = c("number", "number")),
  overall_surface_efficiency = list(names = c("fin_efficiency", "fin_area", "total_area"), kinds = c("number", "number", "number")),
  annular_fin_efficiency_adiabatic_tip = list(names = c("inner_mr", "outer_mr"), kinds = c("number", "number")),
  annular_fin_efficiency_convective_tip = list(names = c("inner_mr", "outer_mr", "tip_parameter"), kinds = c("number", "number", "number"))
)

.as_heat_flow <- function(value) {
  if (length(value) != 1L) stop("heat_flow must be one value", call. = FALSE)
  if (is.character(value)) {
    if (value %in% c("to_fluid", "ToFluid")) return(0L)
    if (value %in% c("from_fluid", "FromFluid")) return(1L)
    stop("heat_flow must be \"to_fluid\" or \"from_fluid\"", call. = FALSE)
  }
  if (is.na(value)) stop("heat_flow must be 0 or 1", call. = FALSE)
  as.integer(value)
}

.as_layout <- function(value) {
  if (length(value) != 1L) stop("layout must be one value", call. = FALSE)
  if (is.character(value)) {
    if (value %in% c("aligned", "Aligned")) return(0L)
    if (value %in% c("staggered", "Staggered")) return(1L)
    stop("layout must be \"aligned\" or \"staggered\"", call. = FALSE)
  }
  if (is.na(value)) stop("layout must be 0 or 1", call. = FALSE)
  as.integer(value)
}

.as_assisting <- function(value) {
  if (length(value) != 1L) stop("assisting must be one value", call. = FALSE)
  if (is.character(value)) {
    if (value %in% c("assisting", "true", "TRUE")) return(1L)
    if (value %in% c("opposing", "false", "FALSE")) return(0L)
    stop("assisting must be \"assisting\" or \"opposing\"", call. = FALSE)
  }
  if (is.logical(value)) {
    if (is.na(value)) stop("assisting must be TRUE or FALSE", call. = FALSE)
    return(as.integer(value))
  }
  if (is.na(value)) stop("assisting must be 0 or 1", call. = FALSE)
  as.integer(value)
}

.as_rows <- function(value) {
  if (length(value) != 1L || is.na(value)) {
    stop("rows must be one whole number", call. = FALSE)
  }
  number <- as.numeric(value)
  if (!is.finite(number) || number < 0 || number > 4294967295 || number != floor(number)) {
    stop("rows must be a whole number from 0 to 4294967295", call. = FALSE)
  }
  if (number > 2147483647) number else as.integer(number)
}

.htconv_range_name <- function(code) {
  code <- as.integer(code)
  if (is.na(code) || code == 0L) {
    NULL
  } else if (code >= 1L && code <= length(.range_names)) {
    .range_names[[code]]
  } else {
    "other"
  }
}

.htconv_stop <- function(raw) {
  kind_name <- raw$kind_name
  if (!nzchar(kind_name)) kind_name <- "unknown_error"
  label <- switch(
    kind_name,
    invalid_input = "Invalid input",
    no_value = "No value",
    out_of_range = "Out of range",
    null_pointer = "Null pointer",
    panic = "Panic",
    unknown_error = "Unknown error",
    kind_name
  )
  name <- raw$field
  if (!nzchar(name)) name <- "(none)"
  message <- sprintf("%s: status %d, name %s", label, raw$status, name)
  if (nzchar(raw$reason)) message <- paste0(message, ". ", raw$reason)
  cond <- structure(
    list(
      message = message,
      status = as.integer(raw$status),
      kind = as.integer(raw$kind),
      kind_name = kind_name,
      name = raw$field,
      reason = raw$reason,
      call = sys.call(-1)
    ),
    class = c(paste0("htconv_", kind_name), "htconv_error", "error", "condition")
  )
  stop(cond)
}

.htconv_plain <- function(name, args, use_f32) {
  raw <- .Call("ricemath_htconv_call", name, args, isTRUE(use_f32), PACKAGE = "ricemath.htconv")
  if (raw$status != 0L) .htconv_stop(raw)
  structure(
    list(value = raw$value, out_of_range = .htconv_range_name(raw$out_of_range)),
    class = "htconv_estimate"
  )
}

# Uncertain inputs. A caller's S3 object is an uncertain number when the caller's
# environment has the generics nominal() and std_dev() and they answer for the object.
# covariance(x, y) is optional. Only these names and the caller's operators are used.

.htconv_type_error <- function(message) {
  stop(structure(
    list(message = message, call = NULL),
    class = c("htconv_type_error", "error", "condition")
  ))
}

# The generic is called from the caller's environment so that the caller's S3 methods
# are found, also when they are defined below the top level.
.htconv_try <- function(env, fn, ...) {
  if (is.null(fn)) return(NULL)
  tryCatch(do.call(fn, list(...), envir = env), error = function(e) NULL)
}

# Operators run in the caller's environment, so the caller's S3 operator methods are found.
.htconv_op <- function(env, op, a, b) do.call(op, list(a, b), envir = env)

.htconv_uncertain <- function(name, args, use_f32, env) {
  sig <- .htconv_signature[[name]]
  nominal_fn <- get0("nominal", envir = env, mode = "function")
  std_fn <- get0("std_dev", envir = env, mode = "function")
  cov_fn <- get0("covariance", envir = env, mode = "function")
  n_arg <- length(args)
  measured <- logical(n_arg)
  nominal_all <- vector("list", n_arg)
  std_all <- numeric(n_arg)
  for (i in seq_len(n_arg)) {
    a <- args[[i]]
    label <- sig$names[[i]]
    if (is.list(a) && !is.object(a) && any(vapply(a, is.object, NA))) {
      .htconv_type_error(sprintf(
        "%s: uncertain numbers are not supported in batch arrays", label
      ))
    }
    if (!is.object(a) || sig$kinds[[i]] != "number") next
    nom <- .htconv_try(env, nominal_fn, a)
    if (is.null(nom)) next
    sd <- .htconv_try(env, std_fn, a)
    if (is.null(sd)) next
    if (length(nom) != 1L || length(sd) != 1L) {
      .htconv_type_error(sprintf(
        "%s: uncertain numbers are not supported in batch arrays", label
      ))
    }
    if (!is.numeric(nom)) {
      .htconv_type_error(sprintf("nominal of %s must be a number", label))
    }
    if (!is.numeric(sd) || is.na(sd) || !is.finite(sd) || sd < 0) {
      .htconv_stop(list(
        status = 1L + 256L * i, kind = 1L, kind_name = "invalid_input",
        field = "std_dev",
        reason = sprintf("of input %s must be finite and not negative", label)
      ))
    }
    measured[[i]] <- TRUE
    nominal_all[[i]] <- as.double(nom)
    std_all[[i]] <- as.double(sd)
  }
  if (!any(measured)) return(.htconv_plain(name, args, use_f32))
  if (!isTRUE(.Call("ricemath_htconv_has_propagate", name, PACKAGE = "ricemath.htconv"))) {
    .htconv_type_error(sprintf("uncertain inputs are not supported for %s", name))
  }
  real <- sig$kinds == "number"
  plain_args <- args
  for (i in which(measured)) plain_args[[i]] <- nominal_all[[i]]
  for (i in which(real & !measured)) {
    a <- args[[i]]
    if (!is.numeric(a) || is.object(a) || length(a) != 1L) {
      return(.htconv_plain(name, args, use_f32))
    }
    nominal_all[[i]] <- as.double(a)
  }
  index <- which(real)
  nominal <- as.double(unlist(nominal_all[index]))
  std <- std_all[index]
  m <- length(index)
  corr <- NULL
  which_m <- which(measured[index])
  if (!is.null(cov_fn) && length(which_m) > 1L) {
    matrix <- diag(1, m)
    for (p in seq_along(which_m)) for (q in seq_len(p - 1L)) {
      a <- which_m[[p]]
      b <- which_m[[q]]
      if (std[[a]] > 0 && std[[b]] > 0) {
        xa <- args[[index[[a]]]]
        xb <- args[[index[[b]]]]
        value <- .htconv_try(env, cov_fn, xa, xb)
        if (is.null(value)) value <- .htconv_try(env, cov_fn, xb, xa)
        if (!is.null(value)) {
          if (!is.numeric(value) || length(value) != 1L || !is.finite(value)) {
            .htconv_type_error("covariance must be one finite number")
          }
          matrix[a, b] <- matrix[b, a] <- value / (std[[a]] * std[[b]])
        }
      }
    }
    corr <- as.double(t(matrix))
  }
  fixed <- as.integer(unlist(args[sig$kinds %in% c("heat_flow", "layout", "assisting")]))
  raw <- .Call(
    "ricemath_htconv_propagate", name, nominal, as.double(std), corr, fixed,
    isTRUE(use_f32), PACKAGE = "ricemath.htconv"
  )
  if (raw$status != 0L) .htconv_stop(raw)
  kind <- bitwAnd(raw$note, 255L)
  if (kind == 2L) {
    .htconv_stop(list(
      status = 2L + (raw$note - kind), kind = 2L, kind_name = "no_value",
      field = "value", reason = raw$note_text
    ))
  }
  if (kind == 1L) {
    position <- bitwShiftR(raw$note, 8L)
    input <- if (position >= 1L && position <= m) sig$names[[index[[position]]]] else ""
    warning(structure(
      list(
        message = sprintf("near_limit: input %s: %s", input, raw$note_text),
        call = NULL, input = input, note = raw$note, reason = raw$note_text
      ),
      class = c("htconv_near_limit", "warning", "condition")
    ))
  }
  plain <- .htconv_plain(name, plain_args, use_f32)
  value <- plain$value
  for (p in which_m) {
    x <- args[[index[[p]]]]
    delta <- .htconv_op(env, "-", x, nominal[[p]])
    value <- .htconv_op(env, "+", value, .htconv_op(env, "*", raw$grad[[p]], delta))
  }
  structure(
    list(value = value, out_of_range = plain$out_of_range, unavailable = character()),
    class = "htconv_estimate"
  )
}

.htconv_invoke <- function(name, args, use_f32) {
  for (a in args) {
    if (is.object(a) || is.list(a)) {
      caller <- parent.frame(2)
      return(.htconv_uncertain(name, args, use_f32, caller))
    }
  }
  .htconv_plain(name, args, use_f32)
}

format.htconv_estimate <- function(x, ...) {
  flag <- if (is.null(x$out_of_range)) "NULL" else x$out_of_range
  shown <- if (is.object(x$value)) format(x$value)[[1L]] else sprintf("%g", x$value)
  sprintf("htconv_estimate(value = %s, out_of_range = %s)", shown, flag)
}

print.htconv_estimate <- function(x, ...) {
  cat(format(x), "\n", sep = "")
  invisible(x)
}

htconv_version <- function() {
  .Call("ricemath_htconv_version", PACKAGE = "ricemath.htconv")
}

error_kind <- function(status) {
  .Call("ricemath_htconv_error_kind", as.integer(status), PACKAGE = "ricemath.htconv")
}

error_kind_name <- function(status) {
  .Call("ricemath_htconv_error_kind_name", as.integer(status), PACKAGE = "ricemath.htconv")
}

              dittus_boelter_nusselt <- function(re, pr, heat_flow) {
                heat_flow <- .as_heat_flow(heat_flow)
.htconv_invoke("dittus_boelter_nusselt", list(re, pr, heat_flow), FALSE)
              }

              dittus_boelter_nusselt_f32 <- function(re, pr, heat_flow) {
                heat_flow <- .as_heat_flow(heat_flow)
.htconv_invoke("dittus_boelter_nusselt", list(re, pr, heat_flow), TRUE)
              }

gnielinski_nusselt <- function(re, pr, fd) {
  .htconv_invoke("gnielinski_nusselt", list(re, pr, fd), FALSE)
}

gnielinski_nusselt_f32 <- function(re, pr, fd) {
  .htconv_invoke("gnielinski_nusselt", list(re, pr, fd), TRUE)
}

petukhov_friction_factor <- function(re) {
  .htconv_invoke("petukhov_friction_factor", list(re), FALSE)
}

petukhov_friction_factor_f32 <- function(re) {
  .htconv_invoke("petukhov_friction_factor", list(re), TRUE)
}

sieder_tate_turbulent_nusselt <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("sieder_tate_turbulent_nusselt", list(re, pr, viscosity_ratio), FALSE)
}

sieder_tate_turbulent_nusselt_f32 <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("sieder_tate_turbulent_nusselt", list(re, pr, viscosity_ratio), TRUE)
}

colburn_nusselt <- function(re, pr) {
  .htconv_invoke("colburn_nusselt", list(re, pr), FALSE)
}

colburn_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("colburn_nusselt", list(re, pr), TRUE)
}

petukhov_nusselt <- function(re, pr, fd) {
  .htconv_invoke("petukhov_nusselt", list(re, pr, fd), FALSE)
}

petukhov_nusselt_f32 <- function(re, pr, fd) {
  .htconv_invoke("petukhov_nusselt", list(re, pr, fd), TRUE)
}

hausen_nusselt <- function(re, pr, d_over_l) {
  .htconv_invoke("hausen_nusselt", list(re, pr, d_over_l), FALSE)
}

hausen_nusselt_f32 <- function(re, pr, d_over_l) {
  .htconv_invoke("hausen_nusselt", list(re, pr, d_over_l), TRUE)
}

sieder_tate_laminar_nusselt <- function(re, pr, d_over_l, viscosity_ratio) {
  .htconv_invoke("sieder_tate_laminar_nusselt", list(re, pr, d_over_l, viscosity_ratio), FALSE)
}

sieder_tate_laminar_nusselt_f32 <- function(re, pr, d_over_l, viscosity_ratio) {
  .htconv_invoke("sieder_tate_laminar_nusselt", list(re, pr, d_over_l, viscosity_ratio), TRUE)
}

rohsenow_heat_flux <- function(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t) {
  .htconv_invoke("rohsenow_heat_flux", list(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t), FALSE)
}

rohsenow_heat_flux_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t) {
  .htconv_invoke("rohsenow_heat_flux", list(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, delta_t), TRUE)
}

rohsenow_excess_temperature <- function(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux) {
  .htconv_invoke("rohsenow_excess_temperature", list(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux), FALSE)
}

rohsenow_excess_temperature_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux) {
  .htconv_invoke("rohsenow_excess_temperature", list(rl, rv, ml, kl, cpl, hfg, st, g, csf, n, heat_flux), TRUE)
}

zuber_critical_heat_flux <- function(rl, rv, ml, kl, cpl, hfg, st, g, constant) {
  .htconv_invoke("zuber_critical_heat_flux", list(rl, rv, ml, kl, cpl, hfg, st, g, constant), FALSE)
}

zuber_critical_heat_flux_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, constant) {
  .htconv_invoke("zuber_critical_heat_flux", list(rl, rv, ml, kl, cpl, hfg, st, g, constant), TRUE)
}

nusselt_film_thickness <- function(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t) {
  .htconv_invoke("nusselt_film_thickness", list(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t), FALSE)
}

nusselt_film_thickness_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t) {
  .htconv_invoke("nusselt_film_thickness", list(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t), TRUE)
}

nusselt_film_local_coefficient <- function(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t) {
  .htconv_invoke("nusselt_film_local_coefficient", list(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t), FALSE)
}

nusselt_film_local_coefficient_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t) {
  .htconv_invoke("nusselt_film_local_coefficient", list(rl, rv, ml, kl, cpl, hfg, st, g, x, delta_t), TRUE)
}

nusselt_film_condensation_plate <- function(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t) {
  .htconv_invoke("nusselt_film_condensation_plate", list(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t), FALSE)
}

nusselt_film_condensation_plate_f32 <- function(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t) {
  .htconv_invoke("nusselt_film_condensation_plate", list(rl, rv, ml, kl, cpl, hfg, st, g, length, delta_t), TRUE)
}

condensate_flow_per_width <- function(mean_coefficient, delta_t, length, latent_heat) {
  .htconv_invoke("condensate_flow_per_width", list(mean_coefficient, delta_t, length, latent_heat), FALSE)
}

condensate_flow_per_width_f32 <- function(mean_coefficient, delta_t, length, latent_heat) {
  .htconv_invoke("condensate_flow_per_width", list(mean_coefficient, delta_t, length, latent_heat), TRUE)
}

film_reynolds_number <- function(flow, liquid_viscosity) {
  .htconv_invoke("film_reynolds_number", list(flow, liquid_viscosity), FALSE)
}

film_reynolds_number_f32 <- function(flow, liquid_viscosity) {
  .htconv_invoke("film_reynolds_number", list(flow, liquid_viscosity), TRUE)
}

inclined_plate_gravity <- function(g, angle) {
  .htconv_invoke("inclined_plate_gravity", list(g, angle), FALSE)
}

inclined_plate_gravity_f32 <- function(g, angle) {
  .htconv_invoke("inclined_plate_gravity", list(g, angle), TRUE)
}

flat_plate_laminar_local_nusselt <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_local_nusselt", list(re, pr), FALSE)
}

flat_plate_laminar_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_local_nusselt", list(re, pr), TRUE)
}

flat_plate_laminar_average_nusselt <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_average_nusselt", list(re, pr), FALSE)
}

flat_plate_laminar_average_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_average_nusselt", list(re, pr), TRUE)
}

flat_plate_turbulent_local_nusselt <- function(re, pr) {
  .htconv_invoke("flat_plate_turbulent_local_nusselt", list(re, pr), FALSE)
}

flat_plate_turbulent_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("flat_plate_turbulent_local_nusselt", list(re, pr), TRUE)
}

flat_plate_mixed_average_nusselt <- function(re, pr, re_c) {
  .htconv_invoke("flat_plate_mixed_average_nusselt", list(re, pr, re_c), FALSE)
}

flat_plate_mixed_average_nusselt_f32 <- function(re, pr, re_c) {
  .htconv_invoke("flat_plate_mixed_average_nusselt", list(re, pr, re_c), TRUE)
}

churchill_ozoe_flat_plate_local_nusselt <- function(re, pr) {
  .htconv_invoke("churchill_ozoe_flat_plate_local_nusselt", list(re, pr), FALSE)
}

churchill_ozoe_flat_plate_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("churchill_ozoe_flat_plate_local_nusselt", list(re, pr), TRUE)
}

churchill_bernstein_cylinder_nusselt <- function(re, pr) {
  .htconv_invoke("churchill_bernstein_cylinder_nusselt", list(re, pr), FALSE)
}

churchill_bernstein_cylinder_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("churchill_bernstein_cylinder_nusselt", list(re, pr), TRUE)
}

zukauskas_cylinder_nusselt <- function(re, pr, pr_wall) {
  .htconv_invoke("zukauskas_cylinder_nusselt", list(re, pr, pr_wall), FALSE)
}

zukauskas_cylinder_nusselt_f32 <- function(re, pr, pr_wall) {
  .htconv_invoke("zukauskas_cylinder_nusselt", list(re, pr, pr_wall), TRUE)
}

whitaker_sphere_nusselt <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("whitaker_sphere_nusselt", list(re, pr, viscosity_ratio), FALSE)
}

whitaker_sphere_nusselt_f32 <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("whitaker_sphere_nusselt", list(re, pr, viscosity_ratio), TRUE)
}

churchill_chu_vertical_plate_nusselt <- function(ra, pr) {
  .htconv_invoke("churchill_chu_vertical_plate_nusselt", list(ra, pr), FALSE)
}

churchill_chu_vertical_plate_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("churchill_chu_vertical_plate_nusselt", list(ra, pr), TRUE)
}

churchill_chu_vertical_plate_laminar_nusselt <- function(ra, pr) {
  .htconv_invoke("churchill_chu_vertical_plate_laminar_nusselt", list(ra, pr), FALSE)
}

churchill_chu_vertical_plate_laminar_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("churchill_chu_vertical_plate_laminar_nusselt", list(ra, pr), TRUE)
}

churchill_chu_horizontal_cylinder_nusselt <- function(ra, pr) {
  .htconv_invoke("churchill_chu_horizontal_cylinder_nusselt", list(ra, pr), FALSE)
}

churchill_chu_horizontal_cylinder_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("churchill_chu_horizontal_cylinder_nusselt", list(ra, pr), TRUE)
}

churchill_sphere_natural_nusselt <- function(ra, pr) {
  .htconv_invoke("churchill_sphere_natural_nusselt", list(ra, pr), FALSE)
}

churchill_sphere_natural_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("churchill_sphere_natural_nusselt", list(ra, pr), TRUE)
}

horizontal_plate_upper_hot_nusselt <- function(ra) {
  .htconv_invoke("horizontal_plate_upper_hot_nusselt", list(ra), FALSE)
}

horizontal_plate_upper_hot_nusselt_f32 <- function(ra) {
  .htconv_invoke("horizontal_plate_upper_hot_nusselt", list(ra), TRUE)
}

horizontal_plate_lower_hot_nusselt <- function(ra) {
  .htconv_invoke("horizontal_plate_lower_hot_nusselt", list(ra), FALSE)
}

horizontal_plate_lower_hot_nusselt_f32 <- function(ra) {
  .htconv_invoke("horizontal_plate_lower_hot_nusselt", list(ra), TRUE)
}

hollands_horizontal_enclosure_nusselt <- function(ra) {
  .htconv_invoke("hollands_horizontal_enclosure_nusselt", list(ra), FALSE)
}

hollands_horizontal_enclosure_nusselt_f32 <- function(ra) {
  .htconv_invoke("hollands_horizontal_enclosure_nusselt", list(ra), TRUE)
}

globe_dropkin_horizontal_enclosure_nusselt <- function(ra, pr) {
  .htconv_invoke("globe_dropkin_horizontal_enclosure_nusselt", list(ra, pr), FALSE)
}

globe_dropkin_horizontal_enclosure_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("globe_dropkin_horizontal_enclosure_nusselt", list(ra, pr), TRUE)
}

catton_vertical_enclosure_nusselt <- function(ra, pr, h_over_l) {
  .htconv_invoke("catton_vertical_enclosure_nusselt", list(ra, pr, h_over_l), FALSE)
}

catton_vertical_enclosure_nusselt_f32 <- function(ra, pr, h_over_l) {
  .htconv_invoke("catton_vertical_enclosure_nusselt", list(ra, pr, h_over_l), TRUE)
}

macgregor_emery_vertical_enclosure_nusselt <- function(ra, pr, h_over_l) {
  .htconv_invoke("macgregor_emery_vertical_enclosure_nusselt", list(ra, pr, h_over_l), FALSE)
}

macgregor_emery_vertical_enclosure_nusselt_f32 <- function(ra, pr, h_over_l) {
  .htconv_invoke("macgregor_emery_vertical_enclosure_nusselt", list(ra, pr, h_over_l), TRUE)
}

concentric_cylinders_conductivity_ratio <- function(ra, pr, diameter_ratio) {
  .htconv_invoke("concentric_cylinders_conductivity_ratio", list(ra, pr, diameter_ratio), FALSE)
}

concentric_cylinders_conductivity_ratio_f32 <- function(ra, pr, diameter_ratio) {
  .htconv_invoke("concentric_cylinders_conductivity_ratio", list(ra, pr, diameter_ratio), TRUE)
}

concentric_spheres_conductivity_ratio <- function(ra, pr, diameter_ratio) {
  .htconv_invoke("concentric_spheres_conductivity_ratio", list(ra, pr, diameter_ratio), FALSE)
}

concentric_spheres_conductivity_ratio_f32 <- function(ra, pr, diameter_ratio) {
  .htconv_invoke("concentric_spheres_conductivity_ratio", list(ra, pr, diameter_ratio), TRUE)
}

              zukauskas_tube_bank_nusselt <- function(layout, re, pr, pr_wall, st_over_sl) {
                layout <- .as_layout(layout)
.htconv_invoke("zukauskas_tube_bank_nusselt", list(layout, re, pr, pr_wall, st_over_sl), FALSE)
              }

              zukauskas_tube_bank_nusselt_f32 <- function(layout, re, pr, pr_wall, st_over_sl) {
                layout <- .as_layout(layout)
.htconv_invoke("zukauskas_tube_bank_nusselt", list(layout, re, pr, pr_wall, st_over_sl), TRUE)
              }

              zukauskas_row_correction <- function(layout, rows) {
                layout <- .as_layout(layout)
rows <- .as_rows(rows)
.htconv_invoke("zukauskas_row_correction", list(layout, rows), FALSE)
              }

              zukauskas_row_correction_f32 <- function(layout, rows) {
                layout <- .as_layout(layout)
rows <- .as_rows(rows)
.htconv_invoke("zukauskas_row_correction", list(layout, rows), TRUE)
              }

              tube_bank_max_velocity_ratio <- function(layout, st_over_d, sl_over_d) {
                layout <- .as_layout(layout)
.htconv_invoke("tube_bank_max_velocity_ratio", list(layout, st_over_d, sl_over_d), FALSE)
              }

              tube_bank_max_velocity_ratio_f32 <- function(layout, st_over_d, sl_over_d) {
                layout <- .as_layout(layout)
.htconv_invoke("tube_bank_max_velocity_ratio", list(layout, st_over_d, sl_over_d), TRUE)
              }

fand_cylinder_nusselt <- function(re, pr) {
  .htconv_invoke("fand_cylinder_nusselt", list(re, pr), FALSE)
}

fand_cylinder_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("fand_cylinder_nusselt", list(re, pr), TRUE)
}

perkins_leppert_cylinder_nusselt <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("perkins_leppert_cylinder_nusselt", list(re, pr, viscosity_ratio), FALSE)
}

perkins_leppert_cylinder_nusselt_f32 <- function(re, pr, viscosity_ratio) {
  .htconv_invoke("perkins_leppert_cylinder_nusselt", list(re, pr, viscosity_ratio), TRUE)
}

sanitjai_goldstein_cylinder_nusselt <- function(re, pr) {
  .htconv_invoke("sanitjai_goldstein_cylinder_nusselt", list(re, pr), FALSE)
}

sanitjai_goldstein_cylinder_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("sanitjai_goldstein_cylinder_nusselt", list(re, pr), TRUE)
}

flat_plate_laminar_heat_flux_local_nusselt <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_heat_flux_local_nusselt", list(re, pr), FALSE)
}

flat_plate_laminar_heat_flux_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("flat_plate_laminar_heat_flux_local_nusselt", list(re, pr), TRUE)
}

flat_plate_turbulent_heat_flux_local_nusselt <- function(re, pr) {
  .htconv_invoke("flat_plate_turbulent_heat_flux_local_nusselt", list(re, pr), FALSE)
}

flat_plate_turbulent_heat_flux_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("flat_plate_turbulent_heat_flux_local_nusselt", list(re, pr), TRUE)
}

churchill_ozoe_heat_flux_local_nusselt <- function(re, pr) {
  .htconv_invoke("churchill_ozoe_heat_flux_local_nusselt", list(re, pr), FALSE)
}

churchill_ozoe_heat_flux_local_nusselt_f32 <- function(re, pr) {
  .htconv_invoke("churchill_ozoe_heat_flux_local_nusselt", list(re, pr), TRUE)
}

unheated_start_laminar_factor <- function(xi_over_x) {
  .htconv_invoke("unheated_start_laminar_factor", list(xi_over_x), FALSE)
}

unheated_start_laminar_factor_f32 <- function(xi_over_x) {
  .htconv_invoke("unheated_start_laminar_factor", list(xi_over_x), TRUE)
}

unheated_start_turbulent_factor <- function(xi_over_x) {
  .htconv_invoke("unheated_start_turbulent_factor", list(xi_over_x), FALSE)
}

unheated_start_turbulent_factor_f32 <- function(xi_over_x) {
  .htconv_invoke("unheated_start_turbulent_factor", list(xi_over_x), TRUE)
}

seban_shimazaki_nusselt <- function(pe) {
  .htconv_invoke("seban_shimazaki_nusselt", list(pe), FALSE)
}

seban_shimazaki_nusselt_f32 <- function(pe) {
  .htconv_invoke("seban_shimazaki_nusselt", list(pe), TRUE)
}

skupinski_nusselt <- function(pe) {
  .htconv_invoke("skupinski_nusselt", list(pe), FALSE)
}

skupinski_nusselt_f32 <- function(pe) {
  .htconv_invoke("skupinski_nusselt", list(pe), TRUE)
}

lyon_nusselt <- function(pe) {
  .htconv_invoke("lyon_nusselt", list(pe), FALSE)
}

lyon_nusselt_f32 <- function(pe) {
  .htconv_invoke("lyon_nusselt", list(pe), TRUE)
}

vdi_laminar_mean_nusselt_t <- function(re, pr, d_over_l) {
  .htconv_invoke("vdi_laminar_mean_nusselt_t", list(re, pr, d_over_l), FALSE)
}

vdi_laminar_mean_nusselt_t_f32 <- function(re, pr, d_over_l) {
  .htconv_invoke("vdi_laminar_mean_nusselt_t", list(re, pr, d_over_l), TRUE)
}

shah_entry_mean_nusselt_t <- function(re, pr, d_over_l) {
  .htconv_invoke("shah_entry_mean_nusselt_t", list(re, pr, d_over_l), FALSE)
}

shah_entry_mean_nusselt_t_f32 <- function(re, pr, d_over_l) {
  .htconv_invoke("shah_entry_mean_nusselt_t", list(re, pr, d_over_l), TRUE)
}

shah_london_rectangular_nusselt_t <- function(aspect) {
  .htconv_invoke("shah_london_rectangular_nusselt_t", list(aspect), FALSE)
}

shah_london_rectangular_nusselt_t_f32 <- function(aspect) {
  .htconv_invoke("shah_london_rectangular_nusselt_t", list(aspect), TRUE)
}

shah_london_rectangular_nusselt_h1 <- function(aspect) {
  .htconv_invoke("shah_london_rectangular_nusselt_h1", list(aspect), FALSE)
}

shah_london_rectangular_nusselt_h1_f32 <- function(aspect) {
  .htconv_invoke("shah_london_rectangular_nusselt_h1", list(aspect), TRUE)
}

rectangular_hydraulic_diameter <- function(width, height) {
  .htconv_invoke("rectangular_hydraulic_diameter", list(width, height), FALSE)
}

rectangular_hydraulic_diameter_f32 <- function(width, height) {
  .htconv_invoke("rectangular_hydraulic_diameter", list(width, height), TRUE)
}

haaland_friction_factor <- function(re, rel_roughness) {
  .htconv_invoke("haaland_friction_factor", list(re, rel_roughness), FALSE)
}

haaland_friction_factor_f32 <- function(re, rel_roughness) {
  .htconv_invoke("haaland_friction_factor", list(re, rel_roughness), TRUE)
}

swamee_jain_friction_factor <- function(re, rel_roughness) {
  .htconv_invoke("swamee_jain_friction_factor", list(re, rel_roughness), FALSE)
}

swamee_jain_friction_factor_f32 <- function(re, rel_roughness) {
  .htconv_invoke("swamee_jain_friction_factor", list(re, rel_roughness), TRUE)
}

colebrook_friction_factor <- function(re, rel_roughness) {
  .htconv_invoke("colebrook_friction_factor", list(re, rel_roughness), FALSE)
}

colebrook_friction_factor_f32 <- function(re, rel_roughness) {
  .htconv_invoke("colebrook_friction_factor", list(re, rel_roughness), TRUE)
}

              mixed_convection_nusselt <- function(nu_forced, nu_natural, exponent, assisting) {
                assisting <- .as_assisting(assisting)
.htconv_invoke("mixed_convection_nusselt", list(nu_forced, nu_natural, exponent, assisting), FALSE)
              }

              mixed_convection_nusselt_f32 <- function(nu_forced, nu_natural, exponent, assisting) {
                assisting <- .as_assisting(assisting)
.htconv_invoke("mixed_convection_nusselt", list(nu_forced, nu_natural, exponent, assisting), TRUE)
              }

richardson_number <- function(gr, re) {
  .htconv_invoke("richardson_number", list(gr, re), FALSE)
}

richardson_number_f32 <- function(gr, re) {
  .htconv_invoke("richardson_number", list(gr, re), TRUE)
}

popiel_churchill_vertical_cylinder_nusselt <- function(ra, pr, l_over_d) {
  .htconv_invoke("popiel_churchill_vertical_cylinder_nusselt", list(ra, pr, l_over_d), FALSE)
}

popiel_churchill_vertical_cylinder_nusselt_f32 <- function(ra, pr, l_over_d) {
  .htconv_invoke("popiel_churchill_vertical_cylinder_nusselt", list(ra, pr, l_over_d), TRUE)
}

kuehn_goldstein_horizontal_cylinder_nusselt <- function(ra, pr) {
  .htconv_invoke("kuehn_goldstein_horizontal_cylinder_nusselt", list(ra, pr), FALSE)
}

kuehn_goldstein_horizontal_cylinder_nusselt_f32 <- function(ra, pr) {
  .htconv_invoke("kuehn_goldstein_horizontal_cylinder_nusselt", list(ra, pr), TRUE)
}

straight_fin_efficiency_adiabatic_tip <- function(ml) {
  .htconv_invoke("straight_fin_efficiency_adiabatic_tip", list(ml), FALSE)
}

straight_fin_efficiency_adiabatic_tip_f32 <- function(ml) {
  .htconv_invoke("straight_fin_efficiency_adiabatic_tip", list(ml), TRUE)
}

straight_fin_efficiency_convective_tip <- function(ml, tip_parameter) {
  .htconv_invoke("straight_fin_efficiency_convective_tip", list(ml, tip_parameter), FALSE)
}

straight_fin_efficiency_convective_tip_f32 <- function(ml, tip_parameter) {
  .htconv_invoke("straight_fin_efficiency_convective_tip", list(ml, tip_parameter), TRUE)
}

pin_fin_efficiency_adiabatic_tip <- function(ml) {
  .htconv_invoke("pin_fin_efficiency_adiabatic_tip", list(ml), FALSE)
}

pin_fin_efficiency_adiabatic_tip_f32 <- function(ml) {
  .htconv_invoke("pin_fin_efficiency_adiabatic_tip", list(ml), TRUE)
}

pin_fin_efficiency_convective_tip <- function(ml, tip_parameter) {
  .htconv_invoke("pin_fin_efficiency_convective_tip", list(ml, tip_parameter), FALSE)
}

pin_fin_efficiency_convective_tip_f32 <- function(ml, tip_parameter) {
  .htconv_invoke("pin_fin_efficiency_convective_tip", list(ml, tip_parameter), TRUE)
}

corrected_fin_length <- function(length, area_over_perimeter) {
  .htconv_invoke("corrected_fin_length", list(length, area_over_perimeter), FALSE)
}

corrected_fin_length_f32 <- function(length, area_over_perimeter) {
  .htconv_invoke("corrected_fin_length", list(length, area_over_perimeter), TRUE)
}

overall_surface_efficiency <- function(fin_efficiency, fin_area, total_area) {
  .htconv_invoke("overall_surface_efficiency", list(fin_efficiency, fin_area, total_area), FALSE)
}

overall_surface_efficiency_f32 <- function(fin_efficiency, fin_area, total_area) {
  .htconv_invoke("overall_surface_efficiency", list(fin_efficiency, fin_area, total_area), TRUE)
}

annular_fin_efficiency_adiabatic_tip <- function(inner_mr, outer_mr) {
  .htconv_invoke("annular_fin_efficiency_adiabatic_tip", list(inner_mr, outer_mr), FALSE)
}

annular_fin_efficiency_adiabatic_tip_f32 <- function(inner_mr, outer_mr) {
  .htconv_invoke("annular_fin_efficiency_adiabatic_tip", list(inner_mr, outer_mr), TRUE)
}

annular_fin_efficiency_convective_tip <- function(inner_mr, outer_mr, tip_parameter) {
  .htconv_invoke("annular_fin_efficiency_convective_tip", list(inner_mr, outer_mr, tip_parameter), FALSE)
}

annular_fin_efficiency_convective_tip_f32 <- function(inner_mr, outer_mr, tip_parameter) {
  .htconv_invoke("annular_fin_efficiency_convective_tip", list(inner_mr, outer_mr, tip_parameter), TRUE)
}


zuber_large_plate_constant <- function() {
  .Call("ricemath_htconv_zuber_large_plate_constant", PACKAGE = "ricemath.htconv")
}
