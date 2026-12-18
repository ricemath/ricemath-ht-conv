\name{zukauskas_cylinder_nusselt}
\alias{zukauskas_cylinder_nusselt}
\alias{zukauskas_cylinder_nusselt_f32}
\title{zukauskas_cylinder_nusselt}
\description{
Tells you how well heat moves between a round rod and a fluid that flows across it, when the fluid changes a lot between the wall and the stream. Use it for oils and for large temperature differences.
}
\usage{
zukauskas_cylinder_nusselt(re, pr, pr_wall)
zukauskas_cylinder_nusselt_f32(re, pr, pr_wall)
}
\arguments{
\item{re}{Input of zukauskas_cylinder_nusselt. See the README for its unit and limits.}
\item{pr}{Input of zukauskas_cylinder_nusselt. See the README for its unit and limits.}
\item{pr_wall}{Input of zukauskas_cylinder_nusselt. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
