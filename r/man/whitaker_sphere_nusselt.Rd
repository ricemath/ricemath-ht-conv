\name{whitaker_sphere_nusselt}
\alias{whitaker_sphere_nusselt}
\alias{whitaker_sphere_nusselt_f32}
\title{whitaker_sphere_nusselt}
\description{
Tells you how well heat moves between a ball and a fluid that flows past it. Use it for a drop, a sensor bead or a ball in a stream.
}
\usage{
whitaker_sphere_nusselt(re, pr, viscosity_ratio)
whitaker_sphere_nusselt_f32(re, pr, viscosity_ratio)
}
\arguments{
\item{re}{Input of whitaker_sphere_nusselt. See the README for its unit and limits.}
\item{pr}{Input of whitaker_sphere_nusselt. See the README for its unit and limits.}
\item{viscosity_ratio}{Input of whitaker_sphere_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
