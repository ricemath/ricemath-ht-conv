\name{popiel_churchill_vertical_cylinder_nusselt}
\alias{popiel_churchill_vertical_cylinder_nusselt}
\alias{popiel_churchill_vertical_cylinder_nusselt_f32}
\title{popiel_churchill_vertical_cylinder_nusselt}
\description{
Tells you how well heat moves between an upright pipe and still fluid around it. Use it when the curved wall makes a flat wall estimate too small.
}
\usage{
popiel_churchill_vertical_cylinder_nusselt(ra, pr, l_over_d)
popiel_churchill_vertical_cylinder_nusselt_f32(ra, pr, l_over_d)
}
\arguments{
\item{ra}{Input of popiel_churchill_vertical_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of popiel_churchill_vertical_cylinder_nusselt. See the README for its unit and limits.}
\item{l_over_d}{Input of popiel_churchill_vertical_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
