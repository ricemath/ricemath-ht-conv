\name{kuehn_goldstein_horizontal_cylinder_nusselt}
\alias{kuehn_goldstein_horizontal_cylinder_nusselt}
\alias{kuehn_goldstein_horizontal_cylinder_nusselt_f32}
\title{kuehn_goldstein_horizontal_cylinder_nusselt}
\description{
Tells you how well heat moves between a horizontal pipe and still fluid around it. Use it across a wide range of natural flow strengths.
}
\usage{
kuehn_goldstein_horizontal_cylinder_nusselt(ra, pr)
kuehn_goldstein_horizontal_cylinder_nusselt_f32(ra, pr)
}
\arguments{
\item{ra}{Input of kuehn_goldstein_horizontal_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of kuehn_goldstein_horizontal_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
