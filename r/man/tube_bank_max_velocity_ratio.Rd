\name{tube_bank_max_velocity_ratio}
\alias{tube_bank_max_velocity_ratio}
\alias{tube_bank_max_velocity_ratio_f32}
\title{tube_bank_max_velocity_ratio}
\description{
Tells you how much faster the fluid moves in the narrow gaps of a tube bank than in front of the bank. Use it to find the speed for the Reynolds number of `zukauskas_tube_bank_nusselt`.
}
\usage{
tube_bank_max_velocity_ratio(layout, st_over_d, sl_over_d)
tube_bank_max_velocity_ratio_f32(layout, st_over_d, sl_over_d)
}
\arguments{
\item{layout}{Input of tube_bank_max_velocity_ratio. See the README for its unit and limits.}
\item{st_over_d}{Input of tube_bank_max_velocity_ratio. See the README for its unit and limits.}
\item{sl_over_d}{Input of tube_bank_max_velocity_ratio. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
