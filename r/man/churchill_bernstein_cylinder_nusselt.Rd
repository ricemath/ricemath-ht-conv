\name{churchill_bernstein_cylinder_nusselt}
\alias{churchill_bernstein_cylinder_nusselt}
\alias{churchill_bernstein_cylinder_nusselt_f32}
\title{churchill_bernstein_cylinder_nusselt}
\description{
Tells you how well heat moves between a round rod and a fluid that flows across it. Use it for a wire, a pipe in the wind or a pin in a stream.
}
\usage{
churchill_bernstein_cylinder_nusselt(re, pr)
churchill_bernstein_cylinder_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of churchill_bernstein_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of churchill_bernstein_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
