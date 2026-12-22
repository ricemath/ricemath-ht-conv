test_that("fin references and invalid inputs match in both precisions", {
  arity <- c(straight_fin_efficiency_adiabatic_tip=1, straight_fin_efficiency_convective_tip=2, pin_fin_efficiency_adiabatic_tip=1, pin_fin_efficiency_convective_tip=2, corrected_fin_length=2, overall_surface_efficiency=3, annular_fin_efficiency_adiabatic_tip=2, annular_fin_efficiency_convective_tip=3)
  for (single in c(FALSE, TRUE)) {
    for (file in c("fin.tsv", "annular_fin.tsv")) {
      path <- file.path(repo_root(), "tests/data/fin", file)
      rows <- read.delim(path, comment.char = "#", check.names = FALSE)
      for (i in seq_len(nrow(rows))) {
        annular <- file == "annular_fin.tsv"
        name <- if (annular) "annular_fin_efficiency_convective_tip" else rows[["function"]][[i]]
        offset <- if (annular) 0L else 1L
        args <- as.list(as.numeric(unlist(rows[i, offset + seq_len(arity[[name]])])))
        oracle <- rows$o[[i]]
        tol <- if (annular) { if (single) 4e-6 else 2e-11 } else rows$k[[i]] * 2^(if (single) -23 else -52)
        fn <- get(paste0(name, if (single) "_f32" else ""), asNamespace("ricemath.htconv"))
        result <- do.call(fn, args)
        expect_lte(abs(result$value - oracle), tol * abs(oracle))
        expect_null(result$out_of_range)
        args[[1]] <- -1
        expect_error(do.call(fn, args), class = "htconv_error")
      }
    }
  }
})

test_that("documented fin outputs are exact", {
  expect_equal(straight_fin_efficiency_adiabatic_tip(0)$value, 1)
  expect_equal(straight_fin_efficiency_adiabatic_tip_f32(0)$value, 1)
  expect_equal(straight_fin_efficiency_convective_tip(0, 0)$value, 1)
  expect_equal(straight_fin_efficiency_convective_tip_f32(0, 0)$value, 1)
  expect_equal(pin_fin_efficiency_adiabatic_tip(0)$value, 1)
  expect_equal(pin_fin_efficiency_adiabatic_tip_f32(0)$value, 1)
  expect_equal(pin_fin_efficiency_convective_tip(0, 0)$value, 1)
  expect_equal(pin_fin_efficiency_convective_tip_f32(0, 0)$value, 1)
  expect_equal(corrected_fin_length(1, 1)$value, 2)
  expect_equal(corrected_fin_length_f32(1, 1)$value, 2)
  expect_equal(overall_surface_efficiency(0.5, 1, 2)$value, 0.75)
  expect_equal(overall_surface_efficiency_f32(0.5, 1, 2)$value, 0.75)
  expect_equal(annular_fin_efficiency_adiabatic_tip(1, 1)$value, 1)
  expect_equal(annular_fin_efficiency_adiabatic_tip_f32(1, 1)$value, 1)
  expect_equal(annular_fin_efficiency_convective_tip(1, 1, 1)$value, 1)
  expect_equal(annular_fin_efficiency_convective_tip_f32(1, 1, 1)$value, 1)
})
