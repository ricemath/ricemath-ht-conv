\name{gnielinski_nusselt}
\alias{gnielinski_nusselt}
\alias{gnielinski_nusselt_f32}
\title{gnielinski_nusselt}
\description{
Tells you how well heat moves between a smooth tube and the fluid in it, when you know the friction factor of the tube. Use it when you have a friction factor and need a heat transfer estimate at lower flow speeds.
}
\usage{
gnielinski_nusselt(re, pr, fd)
gnielinski_nusselt_f32(re, pr, fd)
}
\arguments{
\item{re}{Input of gnielinski_nusselt. See the README for its unit and limits.}
\item{pr}{Input of gnielinski_nusselt. See the README for its unit and limits.}
\item{fd}{Input of gnielinski_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
