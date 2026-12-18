\name{hollands_horizontal_enclosure_nusselt}
\alias{hollands_horizontal_enclosure_nusselt}
\alias{hollands_horizontal_enclosure_nusselt_f32}
\title{hollands_horizontal_enclosure_nusselt}
\description{
Tells you how well heat crosses a flat air layer between two horizontal plates, when the lower plate is hot. Use it for a double window that lies flat or for a solar collector.
}
\usage{
hollands_horizontal_enclosure_nusselt(ra)
hollands_horizontal_enclosure_nusselt_f32(ra)
}
\arguments{
\item{ra}{Input of hollands_horizontal_enclosure_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
