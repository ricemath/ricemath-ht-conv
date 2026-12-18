\name{churchill_sphere_natural_nusselt}
\alias{churchill_sphere_natural_nusselt}
\alias{churchill_sphere_natural_nusselt_f32}
\title{churchill_sphere_natural_nusselt}
\description{
Tells you how well heat moves between a ball and the still fluid around it. Use it for a hot ball, a tank or a sensor head in still air.
}
\usage{
churchill_sphere_natural_nusselt(ra, pr)
churchill_sphere_natural_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of churchill_sphere_natural_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_sphere_natural_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
