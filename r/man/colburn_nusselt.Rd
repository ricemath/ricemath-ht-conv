\name{colburn_nusselt}
\alias{colburn_nusselt}
\alias{colburn_nusselt_f32}
\title{colburn_nusselt}
\description{
Tells you how well heat moves in a smooth tube with rough flow, when the fluid properties stay almost the same from the wall to the middle. It is a simple choice for gases and thin liquids.
}
\usage{
colburn_nusselt(re, pr)
colburn_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of colburn_nusselt. See the README for its unit and limits.}
\item{pr}{Input of colburn_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
