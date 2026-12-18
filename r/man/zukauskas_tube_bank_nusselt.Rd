\name{zukauskas_tube_bank_nusselt}
\alias{zukauskas_tube_bank_nusselt}
\alias{zukauskas_tube_bank_nusselt_f32}
\title{zukauskas_tube_bank_nusselt}
\description{
Tells you how well heat moves in a bank of tubes with a fluid that flows across them. Use it for a heat exchanger with 20 rows or more.
}
\usage{
zukauskas_tube_bank_nusselt(layout, re, pr, pr_wall, st_over_sl)
zukauskas_tube_bank_nusselt_f32(layout, re, pr, pr_wall, st_over_sl)
}
\arguments{
\item{layout}{Input of zukauskas_tube_bank_nusselt. See the README for its unit and limits.}
\item{re}{Input of zukauskas_tube_bank_nusselt. See the README for its unit and limits.}
\item{pr}{Input of zukauskas_tube_bank_nusselt. See the README for its unit and limits.}
\item{pr_wall}{Input of zukauskas_tube_bank_nusselt. See the README for its unit and limits.}
\item{st_over_sl}{Input of zukauskas_tube_bank_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
