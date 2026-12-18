\name{concentric_spheres_conductivity_ratio}
\alias{concentric_spheres_conductivity_ratio}
\alias{concentric_spheres_conductivity_ratio_f32}
\title{concentric_spheres_conductivity_ratio}
\description{
Tells you how much better a fluid moves heat in the gap between two balls, one inside the other, than the same fluid with no flow would. Use it for a tank within a tank. The answer is the ratio of the effective conductivity to the real conductivity.
}
\usage{
concentric_spheres_conductivity_ratio(ra, pr, diameter_ratio)
concentric_spheres_conductivity_ratio_f32(ra, pr, diameter_ratio)
}
\arguments{
\item{ra}{Input of concentric_spheres_conductivity_ratio. See the README for its unit and limits.}
\item{pr}{Input of concentric_spheres_conductivity_ratio. See the README for its unit and limits.}
\item{diameter_ratio}{Input of concentric_spheres_conductivity_ratio. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
