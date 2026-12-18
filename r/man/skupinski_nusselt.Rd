\name{skupinski_nusselt}
\alias{skupinski_nusselt}
\alias{skupinski_nusselt_f32}
\title{skupinski_nusselt}
\description{
Tells you how well heat moves between a liquid metal and its tube when heat enters the wall at a fixed rate per unit area. Use it for fluids such as liquid sodium that spread heat very quickly.
}
\usage{
skupinski_nusselt(pe)
skupinski_nusselt_f32(pe)
}
\arguments{
\item{pe}{Input of skupinski_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
