\name{flat_plate_laminar_average_nusselt}
\alias{flat_plate_laminar_average_nusselt}
\alias{flat_plate_laminar_average_nusselt_f32}
\title{flat_plate_laminar_average_nusselt}
\description{
Tells you the mean heat transfer of a whole flat plate, when the flow stays smooth over the full length. Use it when the plate is short or the flow is slow.
}
\usage{
flat_plate_laminar_average_nusselt(re, pr)
flat_plate_laminar_average_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of flat_plate_laminar_average_nusselt. See the README for its unit and limits.}
\item{pr}{Input of flat_plate_laminar_average_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
