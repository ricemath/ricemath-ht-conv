\name{churchill_chu_vertical_plate_laminar_nusselt}
\alias{churchill_chu_vertical_plate_laminar_nusselt}
\alias{churchill_chu_vertical_plate_laminar_nusselt_f32}
\title{churchill_chu_vertical_plate_laminar_nusselt}
\description{
Tells you how well heat moves between a tall wall and the still fluid next to it, when the flow along the wall is smooth. Use it when the Rayleigh number is below one billion.
}
\usage{
churchill_chu_vertical_plate_laminar_nusselt(ra, pr)
churchill_chu_vertical_plate_laminar_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of churchill_chu_vertical_plate_laminar_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_chu_vertical_plate_laminar_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
