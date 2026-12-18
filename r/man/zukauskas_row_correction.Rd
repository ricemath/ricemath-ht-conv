\name{zukauskas_row_correction}
\alias{zukauskas_row_correction}
\alias{zukauskas_row_correction_f32}
\title{zukauskas_row_correction}
\description{
Tells you by how much to lower the heat transfer for a bank with fewer than 20 rows. Multiply the result of `zukauskas_tube_bank_nusselt` by this factor.
}
\usage{
zukauskas_row_correction(layout, rows)
zukauskas_row_correction_f32(layout, rows)
}
\arguments{
\item{layout}{Input of zukauskas_row_correction. See the README for its unit and limits.}
\item{rows}{Input of zukauskas_row_correction. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
