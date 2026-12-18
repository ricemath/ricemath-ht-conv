\name{globe_dropkin_horizontal_enclosure_nusselt}
\alias{globe_dropkin_horizontal_enclosure_nusselt}
\alias{globe_dropkin_horizontal_enclosure_nusselt_f32}
\title{globe_dropkin_horizontal_enclosure_nusselt}
\description{
Tells you how well heat crosses a fluid layer between two horizontal plates with a hot lower plate, when the flow is strong. Use it for gases and liquids at high Rayleigh numbers.
}
\usage{
globe_dropkin_horizontal_enclosure_nusselt(ra, pr)
globe_dropkin_horizontal_enclosure_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of globe_dropkin_horizontal_enclosure_nusselt. See the README for its unit and limits.}
\item{pr}{Input of globe_dropkin_horizontal_enclosure_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
