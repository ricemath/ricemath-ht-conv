\name{fand_cylinder_nusselt}
\alias{fand_cylinder_nusselt}
\alias{fand_cylinder_nusselt_f32}
\title{fand_cylinder_nusselt}
\description{
Tells you how well heat moves between a round pipe and fluid flowing across it. Use it as another estimate for flow across a cylinder.
}
\usage{
fand_cylinder_nusselt(re, pr)
fand_cylinder_nusselt_f32(re, pr)
}
\arguments{
\item{re}{Input of fand_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of fand_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
