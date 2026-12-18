\name{macgregor_emery_vertical_enclosure_nusselt}
\alias{macgregor_emery_vertical_enclosure_nusselt}
\alias{macgregor_emery_vertical_enclosure_nusselt_f32}
\title{macgregor_emery_vertical_enclosure_nusselt}
\description{
Tells you how well heat crosses a tall, narrow fluid layer between two upright plates. Use it when the layer is 10 to 40 times higher than its gap.
}
\usage{
macgregor_emery_vertical_enclosure_nusselt(ra, pr, h_over_l)
macgregor_emery_vertical_enclosure_nusselt_f32(ra, pr, h_over_l)
}
\arguments{
\item{ra}{Input of macgregor_emery_vertical_enclosure_nusselt. See the README for its unit and limits.}
\item{pr}{Input of macgregor_emery_vertical_enclosure_nusselt. See the README for its unit and limits.}
\item{h_over_l}{Input of macgregor_emery_vertical_enclosure_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
