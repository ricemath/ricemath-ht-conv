\name{catton_vertical_enclosure_nusselt}
\alias{catton_vertical_enclosure_nusselt}
\alias{catton_vertical_enclosure_nusselt_f32}
\title{catton_vertical_enclosure_nusselt}
\description{
Tells you how well heat crosses a fluid layer between two upright plates, when the layer is not very tall. Use it for a double window or a wall cavity.
}
\usage{
catton_vertical_enclosure_nusselt(ra, pr, h_over_l)
catton_vertical_enclosure_nusselt_f32(ra, pr, h_over_l)
}
\arguments{
\item{ra}{Input of catton_vertical_enclosure_nusselt. See the README for its unit and limits.}
\item{pr}{Input of catton_vertical_enclosure_nusselt. See the README for its unit and limits.}
\item{h_over_l}{Input of catton_vertical_enclosure_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
